//! Repositório local versionado para a configuração não secreta de providers.
//!
//! A configuração fica separada do banco de conversas da M0008. O arquivo contém
//! somente IDs tipados, endpoint allowlisted e referência opaca do Credential
//! Manager. Nunca recebe nem serializa o valor de uma credencial.

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use blocking::unblock;
use capri_application::provider_configuration::{
    ProviderConfiguration, ProviderConfigurationError, ProviderConfigurationFuture,
    ProviderConfigurationInput, ProviderConfigurationRepository,
};
use serde::{Deserialize, Serialize};

const STORAGE_VERSION: u32 = 1;
const MAX_CONFIGURATION_BYTES: u64 = 16 * 1024;
const CONFIGURATION_FILE: &str = "providers.json";

static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredProviderConfiguration {
    schema_version: u32,
    provider_id: String,
    endpoint: String,
    model_id: Option<String>,
    credential_reference: Option<String>,
    enabled: bool,
}

/// Persistência atômica da configuração de provider em LocalAppData/Capri/config.
#[derive(Debug, Clone)]
pub struct FileProviderConfigurationRepository {
    file_path: Option<PathBuf>,
}

impl Default for FileProviderConfigurationRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProviderConfigurationRepository {
    /// Resolve LocalAppData through the Windows Known Folder API via the safe dirs API.
    /// On path-resolution failure the app still starts, but config operations fail closed.
    pub fn new() -> Self {
        let file_path = dirs::data_local_dir()
            .and_then(|local_app_data| Self::resolve_file_path(local_app_data).ok());
        Self { file_path }
    }

    fn resolve_file_path(local_app_data: PathBuf) -> Result<PathBuf, ProviderConfigurationError> {
        let local_root = fs::canonicalize(&local_app_data)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        let app_root = local_app_data.join("Capri");
        fs::create_dir_all(&app_root)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        let canonical_app_root = fs::canonicalize(&app_root)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if !canonical_app_root.starts_with(&local_root) {
            return Err(ProviderConfigurationError::RepositoryUnavailable);
        }

        let config_dir = canonical_app_root.join("config");
        fs::create_dir_all(&config_dir)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        let canonical_config_dir = fs::canonicalize(&config_dir)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if !canonical_config_dir.starts_with(&canonical_app_root) {
            return Err(ProviderConfigurationError::RepositoryUnavailable);
        }

        let file_path = canonical_config_dir.join(CONFIGURATION_FILE);
        reject_reparse_or_non_file(&file_path)?;
        Ok(file_path)
    }

    #[cfg(test)]
    fn at_path(file_path: PathBuf) -> Self {
        Self {
            file_path: Some(file_path),
        }
    }

    fn load_from_path(
        path: &Path,
    ) -> Result<Option<ProviderConfiguration>, ProviderConfigurationError> {
        reject_reparse_or_non_file(path)?;
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(ProviderConfigurationError::RepositoryUnavailable),
        };
        if !metadata.is_file() || metadata.len() > MAX_CONFIGURATION_BYTES {
            return Err(ProviderConfigurationError::CorruptStoredConfiguration);
        }

        let bytes =
            fs::read(path).map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if bytes.len() as u64 > MAX_CONFIGURATION_BYTES {
            return Err(ProviderConfigurationError::CorruptStoredConfiguration);
        }

        let stored: StoredProviderConfiguration = serde_json::from_slice(&bytes)
            .map_err(|_| ProviderConfigurationError::CorruptStoredConfiguration)?;
        if stored.schema_version != STORAGE_VERSION {
            return Err(ProviderConfigurationError::UnsupportedStorageVersion);
        }

        let input = ProviderConfigurationInput {
            provider_id: stored.provider_id,
            endpoint: stored.endpoint,
            model_id: stored.model_id,
            credential_reference: stored.credential_reference,
            enabled: stored.enabled,
        };
        ProviderConfiguration::validate(input)
            .map(Some)
            .map_err(|_| ProviderConfigurationError::CorruptStoredConfiguration)
    }

    fn save_to_path(
        path: &Path,
        configuration: &ProviderConfiguration,
    ) -> Result<(), ProviderConfigurationError> {
        let parent = path
            .parent()
            .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
        fs::create_dir_all(parent)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        reject_reparse_or_non_file(path)?;

        let stored = StoredProviderConfiguration {
            schema_version: STORAGE_VERSION,
            provider_id: configuration.provider_id().as_str().to_owned(),
            endpoint: configuration.endpoint().as_str().to_owned(),
            model_id: configuration
                .model_id()
                .map(|model_id| model_id.as_str().to_owned()),
            credential_reference: configuration
                .credential_reference()
                .map(|reference| reference.as_str().to_owned()),
            enabled: configuration.is_enabled(),
        };
        let bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if bytes.len() as u64 > MAX_CONFIGURATION_BYTES {
            return Err(ProviderConfigurationError::CorruptStoredConfiguration);
        }

        let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let file_name = path
            .file_name()
            .ok_or(ProviderConfigurationError::RepositoryUnavailable)?
            .to_string_lossy();
        let temp_path = parent.join(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            counter
        ));

        let write_result = atomic_replace(path, &temp_path, &bytes);
        if write_result.is_err() {
            let _ = fs::remove_file(&temp_path);
        }
        write_result
    }

    fn delete_from_path(path: &Path) -> Result<(), ProviderConfigurationError> {
        reject_reparse_or_non_file(path)?;
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(ProviderConfigurationError::RepositoryUnavailable),
        }
    }
}

fn reject_reparse_or_non_file(path: &Path) -> Result<(), ProviderConfigurationError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err(ProviderConfigurationError::RepositoryUnavailable)
        }
        Ok(metadata) if !metadata.is_file() => {
            Err(ProviderConfigurationError::RepositoryUnavailable)
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(ProviderConfigurationError::RepositoryUnavailable),
    }
}

fn atomic_replace(
    destination: &Path,
    temporary: &Path,
    bytes: &[u8],
) -> Result<(), ProviderConfigurationError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)
        .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
    write_and_sync(&mut file, bytes)?;
    drop(file);

    fs::rename(temporary, destination)
        .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)
}

fn write_and_sync(file: &mut File, bytes: &[u8]) -> Result<(), ProviderConfigurationError> {
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)
}

impl ProviderConfigurationRepository for FileProviderConfigurationRepository {
    fn load<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<
        'a,
        Result<Option<ProviderConfiguration>, ProviderConfigurationError>,
    > {
        Box::pin(async move {
            let path = self
                .file_path
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            unblock(move || Self::load_from_path(&path)).await
        })
    }

    fn save<'a>(
        &'a self,
        configuration: &'a ProviderConfiguration,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
        Box::pin(async move {
            let path = self
                .file_path
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            let configuration = configuration.clone();
            unblock(move || Self::save_to_path(&path, &configuration)).await
        })
    }

    fn delete<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
        Box::pin(async move {
            let path = self
                .file_path
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            unblock(move || Self::delete_from_path(&path)).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temporary_path() -> PathBuf {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "capri-provider-config-{}-{count}",
                std::process::id()
            ))
            .join(CONFIGURATION_FILE)
    }

    fn valid_configuration() -> ProviderConfiguration {
        ProviderConfiguration::validate(ProviderConfigurationInput {
            provider_id: "ollama".to_owned(),
            endpoint: "http://127.0.0.1:11434".to_owned(),
            model_id: Some("qwen3.5:2b".to_owned()),
            credential_reference: Some("credref-provider-01".to_owned()),
            enabled: true,
        })
        .unwrap()
    }

    #[test]
    fn round_trip_keeps_configuration_versioned_and_secret_free() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        let configuration = valid_configuration();

        futures::executor::block_on(repository.save(&configuration)).unwrap();
        let restored = futures::executor::block_on(repository.load())
            .unwrap()
            .unwrap();

        assert_eq!(restored, configuration);
        let stored = fs::read_to_string(&path).unwrap();
        assert!(stored.contains("\"schema_version\": 1"));
        assert!(stored.contains("credref-provider-01"));
        assert!(!stored.contains("actual-provider-secret"));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn missing_configuration_loads_as_none_and_delete_is_idempotent() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());

        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            None
        );
        futures::executor::block_on(repository.delete()).unwrap();
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn valid_configuration_can_be_replaced_and_removed() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        let first = valid_configuration();
        let second = ProviderConfiguration::validate(ProviderConfigurationInput {
            provider_id: "ollama".to_owned(),
            endpoint: "http://127.0.0.1:11434".to_owned(),
            model_id: Some("qwen3.5:0.8b".to_owned()),
            credential_reference: Some("credref-provider-01".to_owned()),
            enabled: true,
        })
        .unwrap();

        futures::executor::block_on(repository.save(&first)).unwrap();
        futures::executor::block_on(repository.save(&second)).unwrap();

        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            Some(second)
        );

        futures::executor::block_on(repository.delete()).unwrap();
        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            None
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn unsupported_schema_version_fails_closed() {
        let path = temporary_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            br#"{"schema_version":99,"provider_id":"ollama","endpoint":"http://127.0.0.1:11434","model_id":"qwen3.5:2b","credential_reference":null,"enabled":true}"#,
        )
        .unwrap();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());

        assert_eq!(
            futures::executor::block_on(repository.load()),
            Err(ProviderConfigurationError::UnsupportedStorageVersion)
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn corrupt_or_unapproved_endpoint_is_never_loaded() {
        let path = temporary_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            br#"{"schema_version":1,"provider_id":"ollama","endpoint":"http://192.168.1.20:11434","model_id":"qwen3.5:2b","credential_reference":null,"enabled":true}"#,
        )
        .unwrap();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());

        assert_eq!(
            futures::executor::block_on(repository.load()),
            Err(ProviderConfigurationError::CorruptStoredConfiguration)
        );
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn invalid_input_does_not_create_or_replace_persisted_configuration() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        let service = capri_application::provider_configuration::ProviderConfigurationService::new(
            repository,
        );

        let mut invalid = ProviderConfigurationInput {
            provider_id: "ollama".to_owned(),
            endpoint: "http://127.0.0.1:11434".to_owned(),
            model_id: Some("qwen3.5:2b".to_owned()),
            credential_reference: None,
            enabled: true,
        };
        futures::executor::block_on(service.save(invalid.clone())).unwrap();
        let before = fs::read(&path).unwrap();

        invalid.endpoint = "http://10.0.0.7:11434".to_owned();
        assert_eq!(
            futures::executor::block_on(service.save(invalid)),
            Err(ProviderConfigurationError::UnsupportedEndpoint)
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
