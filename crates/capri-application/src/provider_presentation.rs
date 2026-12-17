//! API de apresentação para catálogo e seleção de modelos.
//!
//! Este módulo traduz os tipos de domínio em valores simples consumidos pela
//! UI. A view não depende de Domain nem de adapters da Infrastructure.

use capri_domain::providers::{ModelAvailability, ModelId, ModelProfile, ProviderId};

use crate::model_selection::{
    ModelRequestSnapshot, ModelSelectionService, ProviderFuture, ProviderModelPort,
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

/// Contrato estreito consumido pelo shell para listar e ativar modelos.
/// As mensagens retornadas já são sanitizadas pela camada de Application.
pub trait ProviderPresentationPort: Send + Sync {
    fn list_models<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<Vec<ProviderModelOption>, String>>;

    fn activate_model<'a>(
        &'a self,
        model_id: &'a str,
    ) -> ProviderFuture<'a, Result<ActiveProviderModel, String>>;
}

/// Controller da camada de Application que mantém a seleção validada.
pub struct ProviderModelController<P> {
    selection: ModelSelectionService<P>,
    provider_id: ProviderId,
}

impl<P: ProviderModelPort> ProviderModelController<P> {
    pub fn new(provider: P, provider_id: ProviderId) -> Self {
        Self {
            selection: ModelSelectionService::new(provider),
            provider_id,
        }
    }
}

impl<P: ProviderModelPort> ProviderPresentationPort for ProviderModelController<P> {
    fn list_models<'a>(
        &'a self,
    ) -> ProviderFuture<'a, Result<Vec<ProviderModelOption>, String>> {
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
