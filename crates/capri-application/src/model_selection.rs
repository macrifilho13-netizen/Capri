//! Caso de uso de catálogo e seleção substituível de modelos.
//!
//! A descoberta e validação do provider são assíncronas. O estado ativo só é
//! trocado depois que o modelo e suas capabilities foram validados. Cada
//! requisição recebe um snapshot imutável da seleção vigente.

use std::{future::Future, pin::Pin, sync::Mutex};

use capri_domain::providers::{
    CapabilityStatus, ModelAvailability, ModelCapabilities, ModelId, ModelProfile, ProviderId,
};

pub type ProviderFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Falhas normalizadas do adapter do provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderOperationError {
    Authentication,
    Authorization,
    RateLimited,
    Network,
    Timeout,
    Provider,
    Validation,
    Cancelled,
    Internal,
}

impl ProviderOperationError {
    /// Mensagem acionável e sanitizada para apresentação ao usuário.
    pub fn user_message(self) -> &'static str {
        match self {
            Self::Authentication => {
                "A autenticação do provedor falhou. Confira a credencial cadastrada e tente novamente."
            }
            Self::Authorization => {
                "O provedor ou a política local recusou esta operação. Revise as permissões e a configuração."
            }
            Self::RateLimited => {
                "O limite de solicitações do provedor foi atingido. Aguarde o intervalo indicado antes de tentar novamente."
            }
            Self::Network => {
                "Não foi possível alcançar o provedor. Verifique se o serviço está ativo e acessível."
            }
            Self::Timeout => {
                "O provedor não respondeu dentro do prazo. Verifique o serviço e tente novamente; uma geração pode ter resultado desconhecido."
            }
            Self::Provider => {
                "O provedor retornou uma falha. Verifique o estado do serviço e tente novamente."
            }
            Self::Validation => {
                "A configuração, o modelo ou a resposta do provedor é inválida ou incompatível. Confira o identificador e a versão."
            }
            Self::Cancelled => "A operação foi cancelada.",
            Self::Internal => {
                "Ocorreu uma falha interna. Tente novamente e consulte apenas os registros sanitizados."
            }
        }
    }
}

impl std::fmt::Display for ProviderOperationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.user_message())
    }
}

/// Port assíncrono consumido pelo caso de uso e implementado na Infrastructure.
pub trait ProviderModelPort: Send + Sync {
    fn list_models<'a>(
        &'a self,
        provider_id: &'a ProviderId,
    ) -> ProviderFuture<'a, Result<Vec<ModelProfile>, ProviderOperationError>>;

    fn discover_capabilities<'a>(
        &'a self,
        profile: &'a ModelProfile,
    ) -> ProviderFuture<'a, Result<ModelCapabilities, ProviderOperationError>>;
}

/// Snapshot imutável atribuído a uma nova geração/requisição.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRequestSnapshot {
    profile: ModelProfile,
    capabilities: ModelCapabilities,
    selection_generation: u64,
}

impl ModelRequestSnapshot {
    pub fn profile(&self) -> &ModelProfile {
        &self.profile
    }

    pub fn capabilities(&self) -> &ModelCapabilities {
        &self.capabilities
    }

    pub fn selection_generation(&self) -> u64 {
        self.selection_generation
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelSelectionError {
    Provider(ProviderOperationError),
    ForeignProviderInCatalog,
    ModelNotFound(ModelId),
    ModelNotInstalled(ModelId),
    CapabilityProfileMismatch,
    CapabilitiesNotVerified,
    TextGenerationUnsupported(CapabilityStatus),
    SupersededByNewerSelection,
    NoActiveModel,
    StateUnavailable,
    RequestSequenceExhausted,
    GenerationExhausted,
}

impl ModelSelectionError {
    /// Mensagem sanitizada e acionável para a camada de apresentação.
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Provider(error) => error.user_message(),
            Self::ForeignProviderInCatalog => {
                "O catálogo retornou modelos de um provedor diferente do selecionado."
            }
            Self::ModelNotFound(_) => {
                "O modelo selecionado não está mais no catálogo. Atualize a lista e escolha outro."
            }
            Self::ModelNotInstalled(_) => {
                "O modelo não está instalado neste computador. Instale-o no Ollama antes de selecioná-lo."
            }
            Self::CapabilityProfileMismatch => {
                "Os metadados do modelo mudaram desde a descoberta. Atualize a lista antes de tentar novamente."
            }
            Self::CapabilitiesNotVerified => {
                "O provedor não confirmou as capacidades necessárias para ativar este modelo."
            }
            Self::TextGenerationUnsupported(_) => {
                "Este modelo não confirmou suporte à geração de texto e não pode ser ativado."
            }
            Self::SupersededByNewerSelection => {
                "Uma seleção mais recente substituiu esta tentativa. Confira o modelo atualmente ativo."
            }
            Self::NoActiveModel => "Nenhum modelo foi ativado para novas requisições.",
            Self::StateUnavailable => {
                "O estado de seleção está indisponível. Reinicie a aplicação e tente novamente."
            }
            Self::RequestSequenceExhausted | Self::GenerationExhausted => {
                "O limite interno de operações foi atingido. Reinicie a aplicação antes de continuar."
            }
        }
    }
}

impl std::fmt::Display for ModelSelectionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.user_message())
    }
}

#[derive(Default)]
struct SelectionState {
    latest_request: u64,
    generation: u64,
    active: Option<ModelRequestSnapshot>,
}

/// Gerencia a seleção ativa sem permitir que uma troca incompleta substitua o
/// modelo atual. A última solicitação iniciada vence; respostas atrasadas de
/// solicitações anteriores não podem sobrescrever uma seleção mais recente.
pub struct ModelSelectionService<P> {
    provider: P,
    state: Mutex<SelectionState>,
}

impl<P: ProviderModelPort> ModelSelectionService<P> {
    pub fn new(provider: P) -> Self {
        Self {
            provider,
            state: Mutex::new(SelectionState::default()),
        }
    }

    pub async fn list_models(
        &self,
        provider_id: &ProviderId,
    ) -> Result<Vec<ModelProfile>, ModelSelectionError> {
        let models = self
            .provider
            .list_models(provider_id)
            .await
            .map_err(ModelSelectionError::Provider)?;

        if models
            .iter()
            .any(|profile| profile.provider_id() != provider_id)
        {
            return Err(ModelSelectionError::ForeignProviderInCatalog);
        }

        Ok(models)
    }

    pub async fn switch_model(
        &self,
        provider_id: &ProviderId,
        model_id: &ModelId,
    ) -> Result<ModelRequestSnapshot, ModelSelectionError> {
        // Reserve a ticket before I/O. A newer request supersedes this one even
        // when the older provider operation happens to finish later.
        let ticket = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| ModelSelectionError::StateUnavailable)?;
            state.latest_request = state
                .latest_request
                .checked_add(1)
                .ok_or(ModelSelectionError::RequestSequenceExhausted)?;
            state.latest_request
        };

        let profile = self
            .list_models(provider_id)
            .await?
            .into_iter()
            .find(|profile| profile.model_id() == model_id)
            .ok_or_else(|| ModelSelectionError::ModelNotFound(model_id.clone()))?;

        if profile.availability() != ModelAvailability::Installed {
            return Err(ModelSelectionError::ModelNotInstalled(model_id.clone()));
        }

        let capabilities = self
            .provider
            .discover_capabilities(&profile)
            .await
            .map_err(ModelSelectionError::Provider)?;

        if !capabilities.matches_profile(&profile) {
            return Err(ModelSelectionError::CapabilityProfileMismatch);
        }
        if !capabilities.is_verified() {
            return Err(ModelSelectionError::CapabilitiesNotVerified);
        }
        if capabilities.text_generation() != CapabilityStatus::Supported {
            return Err(ModelSelectionError::TextGenerationUnsupported(
                capabilities.text_generation(),
            ));
        }

        let mut state = self
            .state
            .lock()
            .map_err(|_| ModelSelectionError::StateUnavailable)?;
        if state.latest_request != ticket {
            return Err(ModelSelectionError::SupersededByNewerSelection);
        }

        state.generation = state
            .generation
            .checked_add(1)
            .ok_or(ModelSelectionError::GenerationExhausted)?;
        let snapshot = ModelRequestSnapshot {
            profile,
            capabilities,
            selection_generation: state.generation,
        };
        state.active = Some(snapshot.clone());

        Ok(snapshot)
    }

    /// Captura o modelo efetivo para uma nova requisição.
    pub fn snapshot_for_request(&self) -> Result<ModelRequestSnapshot, ModelSelectionError> {
        let state = self
            .state
            .lock()
            .map_err(|_| ModelSelectionError::StateUnavailable)?;
        state
            .active
            .clone()
            .ok_or(ModelSelectionError::NoActiveModel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::providers::{CapabilityStatus, ModelAvailability, ModelProfile, ProviderId};
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };

    struct FakeProvider {
        models: Vec<ModelProfile>,
        capabilities: Vec<ModelCapabilities>,
        capability_failure: Option<(ModelId, ProviderOperationError)>,
    }

    impl ProviderModelPort for FakeProvider {
        fn list_models<'a>(
            &'a self,
            provider_id: &'a ProviderId,
        ) -> ProviderFuture<'a, Result<Vec<ModelProfile>, ProviderOperationError>> {
            Box::pin(async move {
                Ok(self
                    .models
                    .iter()
                    .filter(|profile| profile.provider_id() == provider_id)
                    .cloned()
                    .collect())
            })
        }

        fn discover_capabilities<'a>(
            &'a self,
            profile: &'a ModelProfile,
        ) -> ProviderFuture<'a, Result<ModelCapabilities, ProviderOperationError>> {
            Box::pin(async move {
                if let Some((failed_model, error)) = &self.capability_failure
                    && profile.model_id() == failed_model
                {
                    return Err(*error);
                }

                self.capabilities
                    .iter()
                    .find(|capabilities| capabilities.matches_profile(profile))
                    .cloned()
                    .ok_or(ProviderOperationError::Provider)
            })
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future = Box::pin(future);

        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    fn setup(
        availability_b: ModelAvailability,
    ) -> (
        ModelSelectionService<FakeProvider>,
        ProviderId,
        ModelId,
        ModelId,
    ) {
        let provider_id = ProviderId::new("ollama").unwrap();
        let model_a = ModelProfile::new(
            provider_id.clone(),
            ModelId::new("model-a:latest").unwrap(),
            "Model A",
            Some("revision-a".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let model_b = ModelProfile::new(
            provider_id.clone(),
            ModelId::new("model-b:latest").unwrap(),
            "Model B",
            Some("revision-b".to_owned()),
            availability_b,
        )
        .unwrap();
        let capabilities = vec![
            capabilities_for(&model_a, CapabilityStatus::Supported, Some(1)),
            capabilities_for(&model_b, CapabilityStatus::Supported, Some(1)),
        ];
        let provider = FakeProvider {
            models: vec![model_a, model_b],
            capabilities,
            capability_failure: None,
        };

        (
            ModelSelectionService::new(provider),
            provider_id,
            ModelId::new("model-a:latest").unwrap(),
            ModelId::new("model-b:latest").unwrap(),
        )
    }

    fn capabilities_for(
        profile: &ModelProfile,
        text_generation: CapabilityStatus,
        verified_at: Option<u64>,
    ) -> ModelCapabilities {
        ModelCapabilities::new(
            profile.provider_id().clone(),
            profile.model_id().clone(),
            profile.revision().map(str::to_owned),
            verified_at,
            text_generation,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
        )
    }

    #[test]
    fn switching_models_preserves_snapshots_for_in_flight_requests() {
        let (service, provider_id, model_a, model_b) = setup(ModelAvailability::Installed);

        let first = block_on(service.switch_model(&provider_id, &model_a)).unwrap();
        let second = block_on(service.switch_model(&provider_id, &model_b)).unwrap();
        let next_request = service.snapshot_for_request().unwrap();

        assert_eq!(first.profile().model_id(), &model_a);
        assert_eq!(second.profile().model_id(), &model_b);
        assert_eq!(first.selection_generation(), 1);
        assert_eq!(next_request.profile().model_id(), &model_b);
        assert_eq!(next_request.selection_generation(), 2);
        // The already-issued snapshot remains bound to model A.
        assert_eq!(first.profile().model_id(), &model_a);
    }

    #[test]
    fn unavailable_target_does_not_replace_the_active_model() {
        let (service, provider_id, model_a, model_b) = setup(ModelAvailability::NotInstalled);
        block_on(service.switch_model(&provider_id, &model_a)).unwrap();

        let result = block_on(service.switch_model(&provider_id, &model_b));
        assert_eq!(
            result,
            Err(ModelSelectionError::ModelNotInstalled(model_b.clone()))
        );
        assert_eq!(
            service.snapshot_for_request().unwrap().profile().model_id(),
            &model_a
        );
    }

    #[test]
    fn unverified_capabilities_do_not_replace_the_active_model() {
        let provider_id = ProviderId::new("ollama").unwrap();
        let model_a = ModelProfile::new(
            provider_id.clone(),
            ModelId::new("model-a:latest").unwrap(),
            "Model A",
            Some("revision-a".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let model_b = ModelProfile::new(
            provider_id.clone(),
            ModelId::new("model-b:latest").unwrap(),
            "Model B",
            Some("revision-b".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let provider = FakeProvider {
            models: vec![model_a.clone(), model_b.clone()],
            capabilities: vec![
                capabilities_for(&model_a, CapabilityStatus::Supported, Some(1)),
                capabilities_for(&model_b, CapabilityStatus::Supported, None),
            ],
            capability_failure: None,
        };
        let service = ModelSelectionService::new(provider);

        block_on(service.switch_model(&provider_id, model_a.model_id())).unwrap();
        assert_eq!(
            block_on(service.switch_model(&provider_id, model_b.model_id())),
            Err(ModelSelectionError::CapabilitiesNotVerified)
        );
        assert_eq!(
            service.snapshot_for_request().unwrap().profile().model_id(),
            model_a.model_id()
        );
    }

    #[test]
    fn unknown_optional_capabilities_remain_unknown_not_supported() {
        let (service, provider_id, model_a, _) = setup(ModelAvailability::Installed);
        let active = block_on(service.switch_model(&provider_id, &model_a)).unwrap();

        assert_eq!(active.capabilities().streaming(), CapabilityStatus::Unknown);
        assert_eq!(
            active.capabilities().tool_calling(),
            CapabilityStatus::Unknown
        );
        assert_eq!(
            active.capabilities().cancellation(),
            CapabilityStatus::Unknown
        );
    }

    #[test]
    fn no_model_is_available_before_a_successful_selection() {
        let (service, _, _, _) = setup(ModelAvailability::Installed);
        assert_eq!(
            service.snapshot_for_request(),
            Err(ModelSelectionError::NoActiveModel)
        );
    }

    #[test]
    fn provider_timeout_does_not_replace_the_active_model() {
        let (_, provider_id, model_a, model_b) = setup(ModelAvailability::Installed);
        // Rebuild the service with a provider that times out only while
        // discovering capabilities for the second model.
        let model_a_profile = ModelProfile::new(
            provider_id.clone(),
            model_a.clone(),
            "Model A",
            Some("revision-a".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let model_b_profile = ModelProfile::new(
            provider_id.clone(),
            model_b.clone(),
            "Model B",
            Some("revision-b".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let provider = FakeProvider {
            models: vec![model_a_profile.clone(), model_b_profile.clone()],
            capabilities: vec![
                capabilities_for(&model_a_profile, CapabilityStatus::Supported, Some(1)),
                capabilities_for(&model_b_profile, CapabilityStatus::Supported, Some(1)),
            ],
            capability_failure: Some((model_b.clone(), ProviderOperationError::Timeout)),
        };
        let service = ModelSelectionService::new(provider);

        block_on(service.switch_model(&provider_id, &model_a)).unwrap();
        assert_eq!(
            block_on(service.switch_model(&provider_id, &model_b)),
            Err(ModelSelectionError::Provider(
                ProviderOperationError::Timeout
            ))
        );
        assert_eq!(
            service.snapshot_for_request().unwrap().profile().model_id(),
            &model_a
        );
    }

    #[test]
    fn provider_errors_have_actionable_sanitized_user_messages() {
        let errors = [
            ProviderOperationError::Authentication,
            ProviderOperationError::Authorization,
            ProviderOperationError::RateLimited,
            ProviderOperationError::Network,
            ProviderOperationError::Timeout,
            ProviderOperationError::Provider,
            ProviderOperationError::Validation,
            ProviderOperationError::Cancelled,
            ProviderOperationError::Internal,
        ];

        for error in errors {
            assert!(!error.user_message().trim().is_empty());
            assert_eq!(error.to_string(), error.user_message());
            assert!(!error.user_message().contains("token"));
            assert!(!error.user_message().contains("secret"));
        }
    }

    #[test]
    fn model_selection_errors_have_actionable_sanitized_user_messages() {
        let provider = ProviderOperationError::Network;
        let errors = [
            ModelSelectionError::Provider(provider),
            ModelSelectionError::ForeignProviderInCatalog,
            ModelSelectionError::ModelNotFound(ModelId::new("model-a:latest").unwrap()),
            ModelSelectionError::ModelNotInstalled(ModelId::new("model-b:latest").unwrap()),
            ModelSelectionError::CapabilityProfileMismatch,
            ModelSelectionError::CapabilitiesNotVerified,
            ModelSelectionError::TextGenerationUnsupported(CapabilityStatus::Unknown),
            ModelSelectionError::SupersededByNewerSelection,
            ModelSelectionError::NoActiveModel,
            ModelSelectionError::StateUnavailable,
            ModelSelectionError::RequestSequenceExhausted,
            ModelSelectionError::GenerationExhausted,
        ];

        for error in errors {
            assert!(!error.user_message().trim().is_empty());
            assert_eq!(error.to_string(), error.user_message());
            assert!(!error.user_message().contains("token"));
            assert!(!error.user_message().contains("secret"));
        }
    }
}
