//! Tipos puros para catálogo, capacidades e identidade de modelos.
//!
//! Este módulo não conhece HTTP, sistema operacional, armazenamento ou UI.

use std::fmt;

/// Identificador estável de um provedor.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProviderId(String);

/// Identificador/tag exata de um modelo retornada pelo provedor.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelId(String);

/// Erros de validação de identificadores e perfis de modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelProfileError {
    EmptyIdentifier,
    InvalidIdentifier,
    EmptyDisplayName,
    InvalidRevision,
}

impl fmt::Display for ModelProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyIdentifier => formatter.write_str("identifier must not be empty"),
            Self::InvalidIdentifier => {
                formatter.write_str("identifier contains invalid characters or exceeds its limit")
            },
            Self::EmptyDisplayName => formatter.write_str("display name must not be empty"),
            Self::InvalidRevision => formatter.write_str("model revision is invalid"),
        }
    }
}

impl std::error::Error for ModelProfileError {}

fn validate_identifier(value: &str, max_len: usize) -> Result<(), ModelProfileError> {
    if value.trim().is_empty() {
        return Err(ModelProfileError::EmptyIdentifier);
    }
    if value.len() > max_len
        || value
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return Err(ModelProfileError::InvalidIdentifier);
    }
    Ok(())
}

impl ProviderId {
    pub fn new(value: impl Into<String>) -> Result<Self, ModelProfileError> {
        let value = value.into();
        validate_identifier(&value, 64)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ModelId {
    pub fn new(value: impl Into<String>) -> Result<Self, ModelProfileError> {
        let value = value.into();
        validate_identifier(&value, 256)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Estado de disponibilidade do modelo no host do provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelAvailability {
    Installed,
    NotInstalled,
    Unknown,
}

/// Perfil descoberto para um modelo; IDs técnicos não são inferidos do nome visível.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelProfile {
    provider_id: ProviderId,
    model_id: ModelId,
    display_name: String,
    revision: Option<String>,
    availability: ModelAvailability,
}

impl ModelProfile {
    pub fn new(
        provider_id: ProviderId,
        model_id: ModelId,
        display_name: impl Into<String>,
        revision: Option<String>,
        availability: ModelAvailability,
    ) -> Result<Self, ModelProfileError> {
        let display_name = display_name.into();
        if display_name.trim().is_empty() {
            return Err(ModelProfileError::EmptyDisplayName);
        }
        if display_name.len() > 256 || display_name.chars().any(char::is_control) {
            return Err(ModelProfileError::InvalidIdentifier);
        }
        if let Some(revision) = revision.as_deref() {
            if revision.trim().is_empty()
                || revision.len() > 256
                || revision.chars().any(char::is_control)
            {
                return Err(ModelProfileError::InvalidRevision);
            }
        }
        Ok(Self {
            provider_id,
            model_id,
            display_name,
            revision,
            availability,
        })
    }

    pub fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    pub fn availability(&self) -> ModelAvailability {
        self.availability
    }
}

/// Estado de uma capability descoberta, sem presumir suporte pelo nome do modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityStatus {
    Supported,
    Unsupported,
    Unknown,
}

/// Snapshot datado de capabilities, vinculado ao provider/model/revisão efetivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCapabilities {
    provider_id: ProviderId,
    model_id: ModelId,
    revision: Option<String>,
    verified_at_unix_ms: Option<u64>,
    text_generation: CapabilityStatus,
    streaming: CapabilityStatus,
    tool_calling: CapabilityStatus,
    structured_output: CapabilityStatus,
    vision_input: CapabilityStatus,
    cancellation: CapabilityStatus,
}

impl ModelCapabilities {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        provider_id: ProviderId,
        model_id: ModelId,
        revision: Option<String>,
        verified_at_unix_ms: Option<u64>,
        text_generation: CapabilityStatus,
        streaming: CapabilityStatus,
        tool_calling: CapabilityStatus,
        structured_output: CapabilityStatus,
        vision_input: CapabilityStatus,
        cancellation: CapabilityStatus,
    ) -> Self {
        Self {
            provider_id,
            model_id,
            revision,
            verified_at_unix_ms,
            text_generation,
            streaming,
            tool_calling,
            structured_output,
            vision_input,
            cancellation,
        }
    }

    pub fn matches_profile(&self, profile: &ModelProfile) -> bool {
        self.provider_id == profile.provider_id
            && self.model_id == profile.model_id
            && self.revision.as_deref() == profile.revision.as_deref()
    }

    pub fn is_verified(&self) -> bool {
        self.verified_at_unix_ms.is_some()
    }

    pub fn provider_id(&self) -> &ProviderId {
        &self.provider_id
    }

    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }

    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    pub fn verified_at_unix_ms(&self) -> Option<u64> {
        self.verified_at_unix_ms
    }

    pub fn text_generation(&self) -> CapabilityStatus {
        self.text_generation
    }

    pub fn streaming(&self) -> CapabilityStatus {
        self.streaming
    }

    pub fn tool_calling(&self) -> CapabilityStatus {
        self.tool_calling
    }

    pub fn structured_output(&self) -> CapabilityStatus {
        self.structured_output
    }

    pub fn vision_input(&self) -> CapabilityStatus {
        self.vision_input
    }

    pub fn cancellation(&self) -> CapabilityStatus {
        self.cancellation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_ids_accept_provider_tags_but_reject_whitespace() {
        assert!(ModelId::new("qwen3.5:2b").is_ok());
        assert!(ModelId::new("llama3.2:latest").is_ok());
        assert_eq!(
            ModelId::new(" model with spaces "),
            Err(ModelProfileError::InvalidIdentifier)
        );
    }

    #[test]
    fn capabilities_are_bound_to_the_exact_model_revision() {
        let provider = ProviderId::new("ollama").unwrap();
        let model = ModelId::new("model-a:latest").unwrap();
        let profile = ModelProfile::new(
            provider.clone(),
            model.clone(),
            "Model A",
            Some("revision-a".to_owned()),
            ModelAvailability::Installed,
        )
        .unwrap();
        let capabilities = ModelCapabilities::new(
            provider,
            model,
            Some("revision-b".to_owned()),
            Some(1),
            CapabilityStatus::Supported,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
            CapabilityStatus::Unknown,
        );
        assert!(!capabilities.matches_profile(&profile));
    }
}
