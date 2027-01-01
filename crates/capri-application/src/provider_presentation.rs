//! API de apresentação para catálogo, seleção e preferência persistente de modelos.
//!
//! Este módulo traduz os tipos de domínio em valores simples consumidos pela
//! UI. A view não depende de Domain nem de adapters da Infrastructure.

use capri_domain::providers::{ModelAvailability, ModelId, ModelProfile, ProviderId};

use crate::{
    model_selection::{
        ModelRequestSnapshot, ModelSelectionService, ProviderFuture, ProviderModelPort,
    },
    provider_configuration::{
        OLLAMA_LOOPBACK_ENDPOINT, OLLAMA_PROVIDER_ID, ProviderConfigurationInput,
        ProviderConfigurationRepository, ProviderConfigurationService,
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModelOption {
    model_id: String,
    display_name: String,
    revision: Option<String>,
    installed: bool,
}

impl ProviderModelOption {
    fn from_profile(profile: &ModelProfile) -> Self {
        Self {
            model_id: profile.model_id().as_str().to_owned(),
            display_name: profile.display_name().to_owned(),
            revision: profile.revision().map(str::to_owned),
            installed: profile.availability() == ModelAvailability::Installed,
        }
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    pub fn is_installed(&self) -> bool {
        self.installed
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveProviderModel {
    model: ProviderModelOption,
    selection_generation: u64,
}

impl ActiveProviderModel {
    fn from_snapshot(snapshot: &ModelRequestSnapshot) -> Self {
        Self {
            model: ProviderModelOption::from_profile(snapshot.profile()),
            selection_generation: snapshot.selection_generation(),
        }
    }

    pub fn model(&self) -> &ProviderModelOption {
        &self.model
    }

    pub fn selection_generation(&self) -> u64 {
        self.selection_generation
    }
}

/// Contrato estreito consumido pelo shell. As mensagens são sanitizadas pela
/// camada Application; persistência nunca recebe valores secretos.
pub trait ProviderPresentationPort: Send + Sync {
    fn list_models<'a>(&'a self) -> ProviderFuture<'a, Result<Vec<ProviderModelOption>, String>>;

    fn activate_model<'a>(
        &'a self,
        model_id: &'a str,
    ) -> ProviderFuture<'a, Result<ActiveProviderModel, String>>;

    fn load_saved_model<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<Option<String>, String>>;

    fn save_selected_model<'a>(
        &'a self,
        model_id: &'a str,
    ) -> ProviderFuture<'a, Result<(), String>>;

    fn remove_saved_configuration<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<(), String>>;
}

/// Controller da camada Application que mantém seleção validada e preferência
/// persistente do provider local aprovado.
pub struct ProviderModelController<P, R> {
    selection: ModelSelectionService<P>,
    configuration: ProviderConfigurationService<R>,
    provider_id: ProviderId,
}

impl<P, R> ProviderModelController<P, R>
where
    P: ProviderModelPort,
    R: ProviderConfigurationRepository,
{
    pub fn new(provider: P, repository: R, provider_id: ProviderId) -> Self {
        Self {
            selection: ModelSelectionService::new(provider),
            configuration: ProviderConfigurationService::new(repository),
            provider_id,
        }
    }
}

impl<P, R> ProviderPresentationPort for ProviderModelController<P, R>
where
    P: ProviderModelPort,
    R: ProviderConfigurationRepository,
{
    fn list_models<'a>(&'a self) -> ProviderFuture<'a, Result<Vec<ProviderModelOption>, String>> {
        Box::pin(async move {
            let profiles = self
                .selection
                .list_models(&self.provider_id)
                .await
                .map_err(|error| error.to_string())?;

            Ok(profiles
                .iter()
                .map(ProviderModelOption::from_profile)
                .collect())
        })
    }

    fn activate_model<'a>(
        &'a self,
        model_id: &'a str,
    ) -> ProviderFuture<'a, Result<ActiveProviderModel, String>> {
        Box::pin(async move {
            let model_id = ModelId::new(model_id.to_owned())
                .map_err(|_| "O identificador do modelo é inválido.".to_owned())?;
            let snapshot = self
                .selection
                .switch_model(&self.provider_id, &model_id)
                .await
                .map_err(|error| error.to_string())?;

            Ok(ActiveProviderModel::from_snapshot(&snapshot))
        })
    }

    fn load_saved_model<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<Option<String>, String>> {
        Box::pin(async move {
            let configuration = self
                .configuration
                .load()
                .await
                .map_err(|error| error.to_string())?;

            Ok(configuration
                .filter(|configuration| configuration.is_enabled())
                .and_then(|configuration| {
                    configuration
                        .model_id()
                        .map(|model_id| model_id.as_str().to_owned())
                }))
        })
    }

    fn save_selected_model<'a>(
        &'a self,
        model_id: &'a str,
    ) -> ProviderFuture<'a, Result<(), String>> {
        Box::pin(async move {
            let model_id = ModelId::new(model_id.to_owned())
                .map_err(|_| "O identificador do modelo é inválido.".to_owned())?;
            let models = self
                .selection
                .list_models(&self.provider_id)
                .await
                .map_err(|error| error.to_string())?;
            let installed = models.iter().any(|profile| {
                profile.model_id() == &model_id
                    && profile.availability() == ModelAvailability::Installed
            });
            if !installed {
                return Err(
                    "O modelo selecionado não está instalado no provider local.".to_owned(),
                );
            }

            // Preserve only the opaque Credential Manager reference; never read a secret value.
            let credential_reference = self
                .configuration
                .load()
                .await
                .map_err(|error| error.to_string())?
                .and_then(|configuration| {
                    configuration
                        .credential_reference()
                        .map(|reference| reference.as_str().to_owned())
                });

            self.configuration
                .save(ProviderConfigurationInput {
                    provider_id: OLLAMA_PROVIDER_ID.to_owned(),
                    endpoint: OLLAMA_LOOPBACK_ENDPOINT.to_owned(),
                    model_id: Some(model_id.as_str().to_owned()),
                    credential_reference,
                    enabled: true,
                })
                .await
                .map_err(|error| error.to_string())?;

            Ok(())
        })
    }

    fn remove_saved_configuration<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<(), String>> {
        Box::pin(async move {
            self.configuration
                .delete()
                .await
                .map_err(|error| error.to_string())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_option_preserves_exact_tag_revision_and_installation_state() {
        let provider_id = ProviderId::new("ollama").unwrap();
        let profile = ModelProfile::new(
            provider_id,
            ModelId::new("qwen3.5:2b").unwrap(),
            "Qwen3.5 2B",
            Some("sha256:revision-01".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();

        let option = ProviderModelOption::from_profile(&profile);

        assert_eq!(option.model_id(), "qwen3.5:2b");
        assert_eq!(option.display_name(), "Qwen3.5 2B");
        assert_eq!(option.revision(), Some("sha256:revision-01"));
        assert!(option.is_installed());
    }
}
