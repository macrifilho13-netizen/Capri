//! Repositório local versionado para a configuração não secreta de providers.
//!
//! A configuração fica separada do banco de conversas da M0008. O arquivo contém
//! somente IDs tipados, endpoint allowlisted e referência opaca do Credential
//! Manager. Nunca recebe nem serializa o valor de uma credencial.
//!
//! O diretório é ancorado por um handle; leituras recusam reparse points e
//! hard links adicionais no handle efetivamente aberto. Saves usam publicação
//! atômica relativa ao mesmo diretório.

use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::Duration,
};

use blocking::unblock;
use capri_application::provider_configuration::{
    ProviderConfiguration, ProviderConfigurationError, ProviderConfigurationFuture,
    ProviderConfigurationInput, ProviderConfigurationRepository,
};
use rightkit_fs::state::{EntryKind, StateDir};

use rightkit_fs::handle::{ReadOptions, link_count};
use serde::{Deserialize, Serialize};

#[cfg(windows)]
use rightkit_fs::{file_key::FileKey, private::verify_owner_only};

const STORAGE_VERSION: u32 = 1;
const MAX_CONFIGURATION_BYTES: u64 = 16 * 1024;
const CONFIGURATION_FILE: &str = "providers.json";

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
    state_dir: Option<Arc<StateDir>>,
}

impl Default for FileProviderConfigurationRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl FileProviderConfigurationRepository {
    /// Resolve LocalAppData através da API de Known Folders fornecida por dirs.
    /// Falhas de resolução ou de pinning deixam o repositório indisponível (fail-closed).
    pub fn new() -> Self {
        let state_dir = dirs::data_local_dir()
            .and_then(|local_app_data| Self::resolve_state_dir(local_app_data).ok())
            .map(Arc::new);
        Self { state_dir }
    }

    fn resolve_state_dir(local_app_data: PathBuf) -> Result<StateDir, ProviderConfigurationError> {
        // Não canonicalizar nem voltar a usar um caminho depois de estabelecer a capability:
        // StateDir percorre os componentes e recusa symlink/reparse point em cada abertura.
        let state_path = local_app_data.join("Capri").join("config");
        Self::create_state_dir(&state_path)
    }

    /// A versão publicada 0.5.5 pode responder ERROR_SHARING_VIOLATION quando processos
    /// concorrentes criam/pinam a mesma pasta. Repetimos somente esse erro transitório,
    /// com limite fixo; qualquer outra falha permanece fail-closed.
    fn create_state_dir(path: &Path) -> Result<StateDir, ProviderConfigurationError> {
        const MAX_ATTEMPTS: u8 = 20;

        for attempt in 0..MAX_ATTEMPTS {
            match StateDir::create(path) {
                Ok(directory) => return Ok(directory),
                Err(error) if Self::is_sharing_violation(&error) && attempt + 1 < MAX_ATTEMPTS => {
                    #[cfg(test)]
                    if attempt == 0 || attempt + 2 == MAX_ATTEMPTS {
                        eprintln!("StateDir::create transient sharing error: {error:?}");
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                Err(_error) => {
                    #[cfg(test)]
                    eprintln!("StateDir::create non-retryable error: {_error:?}");
                    return Err(ProviderConfigurationError::RepositoryUnavailable);
                }
            }
        }

        Err(ProviderConfigurationError::RepositoryUnavailable)
    }

    #[cfg(windows)]
    fn is_sharing_violation(error: &rightkit_fs::error::FsError) -> bool {
        matches!(
            error,
            rightkit_fs::error::FsError::Io { source, .. }
                if source.raw_os_error() == Some(32)
        )
    }

    #[cfg(not(windows))]
    fn is_sharing_violation(_error: &rightkit_fs::error::FsError) -> bool {
        false
    }

    #[cfg(windows)]
    fn open_checked_configuration_file(
        state_dir: &StateDir,
    ) -> Result<Option<std::fs::File>, ProviderConfigurationError> {
        const MAX_ATTEMPTS: u8 = 20;

        let shown = state_dir.path().join(CONFIGURATION_FILE);

        for attempt in 0..MAX_ATTEMPTS {
            let entry = match state_dir.stat(CONFIGURATION_FILE) {
                Ok(Some(entry)) if entry.kind == EntryKind::File => entry,
                Ok(None) => return Ok(None),
                Ok(Some(_)) => {
                    return Err(ProviderConfigurationError::RepositoryUnavailable);
                }
                Err(error) if Self::is_sharing_violation(&error) && attempt + 1 < MAX_ATTEMPTS => {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
                Err(_) => return Err(ProviderConfigurationError::RepositoryUnavailable),
            };
            let expected = FileKey {
                volume: entry.dev,
                index: entry.ino,
            };

            // The pinned StateDir rejects every reparse point on the opened handle and
            // opens the child relative to its retained directory handle. Verify the ACL
            // and bind that path result to the exact file identity opened below.
            if let Err(error) = verify_owner_only(&shown) {
                if Self::is_sharing_violation(&error) && attempt + 1 < MAX_ATTEMPTS {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
                return Err(ProviderConfigurationError::RepositoryUnavailable);
            }

            let file = match state_dir.open_read(
                CONFIGURATION_FILE,
                &ReadOptions::new()
                    .require_single_link(true)
                    .share_read_only(true),
            ) {
                Ok(file) => file,
                Err(error) if Self::is_sharing_violation(&error) && attempt + 1 < MAX_ATTEMPTS => {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }
                Err(_) => return Err(ProviderConfigurationError::RepositoryUnavailable),
            };

            let actual = FileKey::of_file(&file, &shown)
                .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
            if actual != expected {
                return Err(ProviderConfigurationError::RepositoryUnavailable);
            }

            if link_count(&file).map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?
                != 1
            {
                return Err(ProviderConfigurationError::RepositoryUnavailable);
            }

            return Ok(Some(file));
        }

        Err(ProviderConfigurationError::RepositoryUnavailable)
    }

    fn load_from_state(
        state_dir: &StateDir,
    ) -> Result<Option<ProviderConfiguration>, ProviderConfigurationError> {
        // Unix: a abertura relativa ao StateDir e a contagem de links são feitas
        // no mesmo handle que será lido.
        #[cfg(not(windows))]
        let mut file = match state_dir.open_read(
            CONFIGURATION_FILE,
            &ReadOptions::new().require_single_link(true),
        ) {
            Ok(file) => file,
            Err(error) if error.is_not_found() => return Ok(None),
            Err(_) => return Err(ProviderConfigurationError::RepositoryUnavailable),
        };

        // Windows: ACL owner-only impede outro SID de obter um handle da origem; a
        // abertura relativa a StateDir fixa o objeto e bloqueia escrita, rename e delete.
        #[cfg(windows)]
        let mut file = match Self::open_checked_configuration_file(state_dir) {
            Ok(Some(file)) => file,
            Ok(None) => return Ok(None),
            Err(_) => return Err(ProviderConfigurationError::RepositoryUnavailable),
        };

        let metadata = file
            .metadata()
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if metadata.len() > MAX_CONFIGURATION_BYTES {
            return Err(ProviderConfigurationError::CorruptStoredConfiguration);
        }

        // Lê um byte além do limite para cobrir crescimento inesperado em plataformas
        // sem compartilhamento obrigatório de leitura.
        let mut bytes = Vec::with_capacity(usize::try_from(metadata.len()).unwrap_or(0));
        (&mut file)
            .take(MAX_CONFIGURATION_BYTES.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
        if bytes.len() as u64 > MAX_CONFIGURATION_BYTES {
            return Err(ProviderConfigurationError::CorruptStoredConfiguration);
        }

        // Recheck the same open object after reading. This detects a hard link
        // introduced during the read on filesystems where links can be added to
        // an already-open file.
        if link_count(&file).map_err(|_| ProviderConfigurationError::RepositoryUnavailable)? != 1 {
            return Err(ProviderConfigurationError::RepositoryUnavailable);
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

    fn save_to_state(
        state_dir: &StateDir,
        configuration: &ProviderConfiguration,
    ) -> Result<(), ProviderConfigurationError> {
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

        // StateDir cria o temporário owner-only e publica por rename handle-relative.
        state_dir
            .write(CONFIGURATION_FILE, &bytes)
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)
    }

    fn delete_from_state(state_dir: &StateDir) -> Result<(), ProviderConfigurationError> {
        // A remoção aceita somente arquivo regular. A chamada remove() é relativa ao
        // handle; no Windows, a abertura final também recusa qualquer reparse point.
        match state_dir.stat(CONFIGURATION_FILE) {
            Ok(None) => return Ok(()),
            Ok(Some(entry)) if entry.kind == EntryKind::File => {}
            Ok(Some(_)) | Err(_) => {
                return Err(ProviderConfigurationError::RepositoryUnavailable);
            }
        }

        state_dir
            .remove(CONFIGURATION_FILE)
            .map(|_| ())
            .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)
    }

    #[cfg(test)]
    fn at_path(file_path: PathBuf) -> Self {
        let directory = file_path
            .parent()
            .expect("test configuration path must have a parent");
        let state_dir = Self::create_state_dir(directory)
            .expect("test state directory must be pinned successfully");
        Self {
            state_dir: Some(Arc::new(state_dir)),
        }
    }
}

impl ProviderConfigurationRepository for FileProviderConfigurationRepository {
    fn load<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<
        'a,
        Result<Option<ProviderConfiguration>, ProviderConfigurationError>,
    > {
        Box::pin(async move {
            let state_dir = self
                .state_dir
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            unblock(move || Self::load_from_state(&state_dir)).await
        })
    }

    fn save<'a>(
        &'a self,
        configuration: &'a ProviderConfiguration,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
        Box::pin(async move {
            let state_dir = self
                .state_dir
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            let configuration = configuration.clone();
            unblock(move || Self::save_to_state(&state_dir, &configuration)).await
        })
    }

    fn delete<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
        Box::pin(async move {
            let state_dir = self
                .state_dir
                .clone()
                .ok_or(ProviderConfigurationError::RepositoryUnavailable)?;
            unblock(move || Self::delete_from_state(&state_dir)).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::{
            Barrier,
            atomic::{AtomicU64, Ordering},
        },
    };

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

        drop(repository);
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

        drop(repository);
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

        drop(repository);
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

        drop(repository);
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

        drop(repository);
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

        drop(service);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn load_rejects_configuration_with_multiple_hard_links() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        futures::executor::block_on(repository.save(&valid_configuration())).unwrap();

        let alias = path.parent().unwrap().join("providers-alias.json");
        fs::hard_link(&path, &alias).unwrap();
        assert_eq!(
            futures::executor::block_on(repository.load()),
            Err(ProviderConfigurationError::RepositoryUnavailable)
        );

        drop(repository);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn replacing_a_hard_linked_entry_does_not_mutate_the_other_link() {
        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        let first = valid_configuration();
        let second = ProviderConfiguration::validate(ProviderConfigurationInput {
            provider_id: "ollama".to_owned(),
            endpoint: "http://127.0.0.1:11434".to_owned(),
            model_id: Some("qwen3.5:0.8b".to_owned()),
            credential_reference: None,
            enabled: true,
        })
        .unwrap();

        futures::executor::block_on(repository.save(&first)).unwrap();
        let alias = path.parent().unwrap().join("providers-alias.json");
        fs::hard_link(&path, &alias).unwrap();
        let original_bytes = fs::read(&alias).unwrap();

        futures::executor::block_on(repository.save(&second)).unwrap();
        assert_eq!(fs::read(&alias).unwrap(), original_bytes);
        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            Some(second)
        );

        drop(repository);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn concurrent_state_directory_creation_is_bounded_and_recovers() {
        const WORKERS: usize = 8;
        let path = temporary_path().parent().unwrap().to_path_buf();
        let barrier = Arc::new(Barrier::new(WORKERS));
        let workers = (0..WORKERS)
            .map(|_| {
                let path = path.clone();
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    FileProviderConfigurationRepository::create_state_dir(&path)
                })
            })
            .collect::<Vec<_>>();

        let results = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>();
        assert!(results.iter().all(Result::is_ok), "{results:?}");
        drop(results);
        let _ = fs::remove_dir_all(path);
    }

    #[cfg(windows)]
    #[test]
    fn relative_read_checks_owner_acl_and_observes_new_hard_links() {
        use rightkit_fs::{handle::link_count, private::verify_owner_only};
        use std::fs::OpenOptions;

        let path = temporary_path();
        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        futures::executor::block_on(repository.save(&valid_configuration())).unwrap();

        verify_owner_only(&path).unwrap();
        let directory = repository.state_dir.as_ref().unwrap();
        let read_handle =
            FileProviderConfigurationRepository::open_checked_configuration_file(directory)
                .unwrap()
                .unwrap();

        assert_eq!(link_count(&read_handle).unwrap(), 1);
        assert!(OpenOptions::new().write(true).open(&path).is_err());
        assert!(fs::rename(&path, path.with_file_name("providers-renamed.json")).is_err());
        assert!(fs::remove_file(&path).is_err());

        // Same-SID processes can create a hard link using NTFS FileLinkInformation
        // despite read-only share mode. The opened handle must observe the changed
        // count, and a fresh load must fail closed until the extra name is removed.
        let alias = path.with_file_name("providers-alias.json");
        fs::hard_link(&path, &alias).unwrap();
        assert_eq!(link_count(&read_handle).unwrap(), 2);

        drop(read_handle);
        assert_eq!(
            futures::executor::block_on(repository.load()),
            Err(ProviderConfigurationError::RepositoryUnavailable)
        );

        fs::remove_file(&alias).unwrap();
        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            Some(valid_configuration())
        );

        drop(repository);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn pinned_state_directory_cannot_be_renamed_while_repository_is_live() {
        let path = temporary_path();
        let directory = path.parent().unwrap().to_path_buf();
        let moved = directory.with_file_name(format!(
            "capri-provider-config-moved-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&moved);

        let repository = FileProviderConfigurationRepository::at_path(path.clone());

        // StateDir pins the directory and its ancestors without FILE_SHARE_DELETE.
        // A same-volume rename must fail while the repository retains that capability.
        assert!(fs::rename(&directory, &moved).is_err());

        futures::executor::block_on(repository.save(&valid_configuration())).unwrap();
        assert_eq!(
            futures::executor::block_on(repository.load()).unwrap(),
            Some(valid_configuration())
        );

        drop(repository);

        // Once every pinned handle is released, the same rename is allowed.
        fs::rename(&directory, &moved).unwrap();
        assert!(!directory.exists());
        assert!(moved.exists());
        let _ = fs::remove_dir_all(moved);
    }

    #[cfg(windows)]
    #[test]
    fn directory_reparse_component_is_refused() {
        use std::os::windows::fs::symlink_dir;

        let junction = temporary_path().parent().unwrap().to_path_buf();
        let outside = junction.with_file_name(format!(
            "capri-provider-config-outside-{}",
            std::process::id()
        ));
        fs::create_dir_all(&outside).unwrap();
        symlink_dir(&outside, &junction)
            .expect("Windows CI must permit creation of a test reparse point");

        assert!(FileProviderConfigurationRepository::create_state_dir(&junction).is_err());

        let _ = fs::remove_dir(&junction);
        let _ = fs::remove_dir_all(outside);
    }

    #[cfg(windows)]
    #[test]
    fn final_file_reparse_point_is_refused_without_touching_target() {
        use std::os::windows::fs::symlink_file;

        let path = temporary_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let outside = path.parent().unwrap().with_file_name(format!(
            "capri-provider-config-target-{}",
            std::process::id()
        ));
        let outside_bytes = b"external-target-must-remain-unchanged";
        fs::write(&outside, outside_bytes).unwrap();
        symlink_file(&outside, &path)
            .expect("Windows CI must permit creation of a test file reparse point");

        let repository = FileProviderConfigurationRepository::at_path(path.clone());
        assert_eq!(
            futures::executor::block_on(repository.load()),
            Err(ProviderConfigurationError::RepositoryUnavailable)
        );
        assert!(futures::executor::block_on(repository.save(&valid_configuration())).is_err());
        assert!(futures::executor::block_on(repository.delete()).is_err());
        assert_eq!(fs::read(&outside).unwrap(), outside_bytes);

        drop(repository);
        let _ = fs::remove_dir_all(path.parent().unwrap());
        let _ = fs::remove_file(outside);
    }
}
