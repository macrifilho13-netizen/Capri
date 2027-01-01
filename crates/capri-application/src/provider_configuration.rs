//! Configuração tipada do provider local aprovado para a Capri 1.0.
//!
//! A configuração guarda somente identificadores e uma referência opaca opcional.
//! Segredos nunca fazem parte do DTO persistido. O endpoint permitido é fixo:
//! qualquer origem LAN, remota, proxy ou endpoint custom é rejeitado.

use std::{future::Future, pin::Pin};

use capri_domain::providers::{ModelId, ModelProfileError, ProviderId};

use crate::secret_store::{SecretReference, SecretStoreError};

pub const OLLAMA_PROVIDER_ID: &str = "ollama";
pub const OLLAMA_LOOPBACK_ENDPOINT: &str = "http://127.0.0.1:11434";

/// Destino de rede aprovado. Não contém uma URL arbitrária fornecida pelo usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderEndpoint {
    OllamaLoopback,
}

impl ProviderEndpoint {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OllamaLoopback => OLLAMA_LOOPBACK_ENDPOINT,
        }
    }
}

/// Entrada não confiável recebida da UI/importação/armazenamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConfigurationInput {
    pub provider_id: String,
    pub endpoint: String,
    pub model_id: Option<String>,
    pub credential_reference: Option<String>,
    pub enabled: bool,
}

/// Configuração já validada e segura para persistir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConfiguration {
    provider_id: ProviderId,
    endpoint: ProviderEndpoint,
    model_id: Option<ModelId>,
    credential_reference: Option<SecretReference>,
    enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderConfigurationError {
    UnsupportedProvider,
    InvalidProviderId,
    UnsupportedEndpoint,
    InvalidModelId,
    InvalidCredentialReference,
    CorruptStoredConfiguration,
    UnsupportedStorageVersion,
    RepositoryUnavailable,
}

impl std::fmt::Display for ProviderConfigurationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::UnsupportedProvider => "O provedor selecionado não é permitido.",
            Self::InvalidProviderId => "O identificador do provedor é inválido.",
            Self::UnsupportedEndpoint => "O endpoint do provedor não está na lista aprovada.",
            Self::InvalidModelId => "O identificador do modelo é inválido.",
            Self::InvalidCredentialReference => "A referência de credencial é inválida.",
            Self::CorruptStoredConfiguration => {
                "A configuração local do provedor está inválida ou corrompida."
            }
            Self::UnsupportedStorageVersion => {
                "A versão da configuração local do provedor não é suportada."
            }
            Self::RepositoryUnavailable => {
                "Não foi possível acessar a configuração local do provedor."
            }
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for ProviderConfigurationError {}

impl ProviderConfiguration {
    /// Valida todos os campos antes de qualquer chamada ao repositório.
    pub fn validate(input: ProviderConfigurationInput) -> Result<Self, ProviderConfigurationError> {
        if input.provider_id != OLLAMA_PROVIDER_ID {
            return Err(ProviderConfigurationError::UnsupportedProvider);
        }

        let provider_id = ProviderId::new(input.provider_id)
            .map_err(|_: ModelProfileError| ProviderConfigurationError::InvalidProviderId)?;

        if input.endpoint != OLLAMA_LOOPBACK_ENDPOINT {
            return Err(ProviderConfigurationError::UnsupportedEndpoint);
        }

        let model_id = input
            .model_id
            .map(ModelId::new)
            .transpose()
            .map_err(|_| ProviderConfigurationError::InvalidModelId)?;

        let credential_reference = input
            .credential_reference
            .map(SecretReference::new)
            .transpose()
            .map_err(|_: SecretStoreError| {
                ProviderConfigurationError::InvalidCredentialReference
            })?;

        Ok(Self {
            provider_id,
            endpoint: ProviderEndpoint::OllamaLoopback,
            model_id,
            credential_reference,
            enabled: input.enabled,
        })
    }

    pub fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    pub const fn endpoint(&self) -> ProviderEndpoint {
        self.endpoint
    }

    pub fn model_id(&self) -> Option<&ModelId> {
        self.model_id.as_ref()
    }

    /// Retorna somente o identificador opaco, nunca o segredo.
    pub fn credential_reference(&self) -> Option<&SecretReference> {
        self.credential_reference.as_ref()
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}

pub type ProviderConfigurationFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Persistência de configurações já validadas. A implementação SQLite deve
/// executar I/O fora da thread de renderização e usar transações.
pub trait ProviderConfigurationRepository: Send + Sync {
    fn load<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<
        'a,
        Result<Option<ProviderConfiguration>, ProviderConfigurationError>,
    >;

    fn save<'a>(
        &'a self,
        configuration: &'a ProviderConfiguration,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>>;

    fn delete<'a>(
        &'a self,
    ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>>;
}

/// Caso de uso que impede persistência de configuração inválida.
pub struct ProviderConfigurationService<R> {
    repository: R,
}

impl<R: ProviderConfigurationRepository> ProviderConfigurationService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn load(&self) -> Result<Option<ProviderConfiguration>, ProviderConfigurationError> {
        self.repository.load().await
    }

    pub async fn save(
        &self,
        input: ProviderConfigurationInput,
    ) -> Result<ProviderConfiguration, ProviderConfigurationError> {
        let configuration = ProviderConfiguration::validate(input)?;
        self.repository.save(&configuration).await?;
        Ok(configuration)
    }

    pub async fn delete(&self) -> Result<(), ProviderConfigurationError> {
        self.repository.delete().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Default)]
    struct FakeRepository {
        stored: Mutex<Option<ProviderConfiguration>>,
        save_count: AtomicUsize,
    }

    impl ProviderConfigurationRepository for FakeRepository {
        fn load<'a>(
            &'a self,
        ) -> ProviderConfigurationFuture<
            'a,
            Result<Option<ProviderConfiguration>, ProviderConfigurationError>,
        > {
            Box::pin(async move {
                self.stored
                    .lock()
                    .map(|stored| stored.clone())
                    .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)
            })
        }

        fn save<'a>(
            &'a self,
            configuration: &'a ProviderConfiguration,
        ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
            Box::pin(async move {
                let mut stored = self
                    .stored
                    .lock()
                    .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
                *stored = Some(configuration.clone());
                self.save_count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
        }

        fn delete<'a>(
            &'a self,
        ) -> ProviderConfigurationFuture<'a, Result<(), ProviderConfigurationError>> {
            Box::pin(async move {
                let mut stored = self
                    .stored
                    .lock()
                    .map_err(|_| ProviderConfigurationError::RepositoryUnavailable)?;
                *stored = None;
                Ok(())
            })
        }
    }

    fn valid_input() -> ProviderConfigurationInput {
        ProviderConfigurationInput {
            provider_id: OLLAMA_PROVIDER_ID.to_owned(),
            endpoint: OLLAMA_LOOPBACK_ENDPOINT.to_owned(),
            model_id: Some("qwen3.5:2b".to_owned()),
            credential_reference: None,
            enabled: true,
        }
    }

    #[test]
    fn accepts_only_the_approved_loopback_provider_and_typed_model_id() {
        let configuration = ProviderConfiguration::validate(valid_input()).unwrap();

        assert_eq!(configuration.provider_id().as_str(), OLLAMA_PROVIDER_ID);
        assert_eq!(configuration.endpoint().as_str(), OLLAMA_LOOPBACK_ENDPOINT);
        assert_eq!(
            configuration.model_id().map(ModelId::as_str),
            Some("qwen3.5:2b")
        );
        assert!(configuration.is_enabled());
    }

    #[test]
    fn rejects_custom_lan_and_remote_endpoints() {
        for endpoint in [
            "http://localhost:11434",
            "http://192.168.1.20:11434",
            "https://ollama.example.com",
            "http://127.0.0.1:11434/",
        ] {
            let mut input = valid_input();
            input.endpoint = endpoint.to_owned();
            assert_eq!(
                ProviderConfiguration::validate(input),
                Err(ProviderConfigurationError::UnsupportedEndpoint)
            );
        }
    }

    #[test]
    fn rejects_unknown_providers_and_invalid_identifiers() {
        let mut input = valid_input();
        input.provider_id = "custom-provider".to_owned();
        assert_eq!(
            ProviderConfiguration::validate(input),
            Err(ProviderConfigurationError::UnsupportedProvider)
        );

        let mut input = valid_input();
        input.model_id = Some("model with spaces".to_owned());
        assert_eq!(
            ProviderConfiguration::validate(input),
            Err(ProviderConfigurationError::InvalidModelId)
        );

        let mut input = valid_input();
        input.credential_reference = Some("reference/with/slash".to_owned());
        assert_eq!(
            ProviderConfiguration::validate(input),
            Err(ProviderConfigurationError::InvalidCredentialReference)
        );
    }

    #[test]
    fn credential_reference_remains_opaque_in_debug_output() {
        let mut input = valid_input();
        input.credential_reference = Some("provider-secret-reference-01".to_owned());
        let configuration = ProviderConfiguration::validate(input).unwrap();
        let debug = format!("{configuration:?}");

        assert!(debug.contains("SecretReference([opaque])"));
        assert!(!debug.contains("provider-secret-reference-01"));
    }

    #[test]
    fn invalid_configuration_never_reaches_repository() {
        let repository = FakeRepository::default();
        let service = ProviderConfigurationService::new(repository);

        let mut input = valid_input();
        input.endpoint = "http://192.168.1.20:11434".to_owned();

        let result = futures::executor::block_on(service.save(input));
        assert_eq!(result, Err(ProviderConfigurationError::UnsupportedEndpoint));
        assert_eq!(service.repository.save_count.load(Ordering::SeqCst), 0);
        assert_eq!(futures::executor::block_on(service.load()).unwrap(), None);
    }

    #[test]
    fn valid_configuration_is_passed_to_repository_only_after_validation() {
        let repository = FakeRepository::default();
        let service = ProviderConfigurationService::new(repository);

        let saved = futures::executor::block_on(service.save(valid_input())).unwrap();
        assert_eq!(saved.model_id().map(ModelId::as_str), Some("qwen3.5:2b"));
        assert_eq!(service.repository.save_count.load(Ordering::SeqCst), 1);
        assert_eq!(
            futures::executor::block_on(service.load()).unwrap(),
            Some(saved)
        );
    }
}
