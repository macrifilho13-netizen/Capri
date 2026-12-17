//! Adapter local para o catálogo e capabilities do Ollama.
//!
//! O endpoint é fixo em loopback. Redirecionamentos e proxies são recusados
//! para impedir que dados de provider saiam do host por configuração ambiental.

use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use capri_application::model_selection::{
    ProviderFuture, ProviderModelPort, ProviderOperationError,
};
use capri_domain::providers::{
    CapabilityStatus, ModelAvailability, ModelCapabilities, ModelId, ModelProfile, ProviderId,
};
use futures::io::AsyncReadExt;
use http_client::{
    AsyncBody, HttpClient, HttpRequestExt, Json, Method, RedirectPolicy, Request, StatusCode,
};
use serde::{Deserialize, Serialize};

const PROVIDER_ID: &str = "ollama";
const BASE_URL: &str = "http://127.0.0.1:11434";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(12);
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;

/// Adapter para um servidor Ollama local.
pub struct OllamaProviderAdapter {
    client: Arc<dyn HttpClient>,
}

impl OllamaProviderAdapter {
    /// Injeta o cliente HTTP gerenciado pela aplicação GPUI.
    pub fn new(client: Arc<dyn HttpClient>) -> Self {
        Self { client }
    }

    fn validate_transport(&self) -> Result<(), ProviderOperationError> {
        // GPUI can wrap its HTTP client with a proxy inferred from environment
        // variables. Local provider content must not pass through a proxy.
        if self.client.proxy().is_some() {
            return Err(ProviderOperationError::Authorization);
        }

        Ok(())
    }

    async fn get_json<T>(&self, path: &'static str) -> Result<T, ProviderOperationError>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.validate_transport()?;

        let request = Request::builder()
            .method(Method::GET)
            .uri(format!("{BASE_URL}{path}"))
            .header("Accept", "application/json")
            .follow_redirects(RedirectPolicy::NoFollow)
            .timeout(REQUEST_TIMEOUT)
            .body(AsyncBody::empty())
            .map_err(|_| ProviderOperationError::Validation)?;

        let response = self
            .client
            .send(request)
            .await
            .map_err(classify_transport_error)?;

        let status = response.status();
        if !status.is_success() {
            return Err(classify_http_status(status));
        }

        let body = response.into_body();
        let mut bytes = Vec::new();
        body.take(MAX_RESPONSE_BYTES + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| ProviderOperationError::Network)?;

        if bytes.len() as u64 > MAX_RESPONSE_BYTES {
            return Err(ProviderOperationError::Validation);
        }

        serde_json::from_slice(&bytes).map_err(|_| ProviderOperationError::Validation)
    }

    async fn post_json<TRequest, TResponse>(
        &self,
        path: &'static str,
        payload: TRequest,
    ) -> Result<TResponse, ProviderOperationError>
    where
        TRequest: Serialize,
        TResponse: for<'de> Deserialize<'de>,
    {
        self.validate_transport()?;

        let request = Request::builder()
            .method(Method::POST)
            .uri(format!("{BASE_URL}{path}"))
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .follow_redirects(RedirectPolicy::NoFollow)
            .timeout(REQUEST_TIMEOUT)
            .body(AsyncBody::from(Json(payload)))
            .map_err(|_| ProviderOperationError::Validation)?;

        let response = self
            .client
            .send(request)
            .await
            .map_err(classify_transport_error)?;

        let status = response.status();
        if !status.is_success() {
            return Err(classify_http_status(status));
        }

        let body = response.into_body();
        let mut bytes = Vec::new();
        body.take(MAX_RESPONSE_BYTES + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| ProviderOperationError::Network)?;

        if bytes.len() as u64 > MAX_RESPONSE_BYTES {
            return Err(ProviderOperationError::Validation);
        }

        serde_json::from_slice(&bytes).map_err(|_| ProviderOperationError::Validation)
    }

    async fn list_models_inner(&self) -> Result<Vec<ModelProfile>, ProviderOperationError> {
        let response: OllamaTagsResponse = self.get_json("/api/tags").await?;
        let provider_id =
            ProviderId::new(PROVIDER_ID).map_err(|_| ProviderOperationError::Internal)?;

        response
            .models
            .into_iter()
            .map(|model| profile_from_tag(model, &provider_id))
            .collect()
    }
}

impl ProviderModelPort for OllamaProviderAdapter {
    fn list_models<'a>(
        &'a self,
        provider_id: &'a ProviderId,
    ) -> ProviderFuture<'a, Result<Vec<ModelProfile>, ProviderOperationError>> {
        Box::pin(async move {
            if provider_id.as_str() != PROVIDER_ID {
                return Err(ProviderOperationError::Validation);
            }

            self.list_models_inner().await
        })
    }

    fn discover_capabilities<'a>(
        &'a self,
        profile: &'a ModelProfile,
    ) -> ProviderFuture<'a, Result<ModelCapabilities, ProviderOperationError>> {
        Box::pin(async move {
            if profile.provider_id().as_str() != PROVIDER_ID {
                return Err(ProviderOperationError::Validation);
            }
            if profile.availability() != ModelAvailability::Installed {
                return Err(ProviderOperationError::Validation);
            }

            // Re-read the catalog immediately before inspecting model metadata.
            // A tag may have been removed or retargeted since the UI listed it.
            let current_profile = self
                .list_models_inner()
                .await?
                .into_iter()
                .find(|item| item.model_id() == profile.model_id())
                .ok_or(ProviderOperationError::Provider)?;
            if current_profile.revision() != profile.revision() {
                return Err(ProviderOperationError::Validation);
            }

            let response: OllamaShowResponse = self
                .post_json(
                    "/api/show",
                    OllamaShowRequest {
                        model: profile.model_id().as_str(),
                        verbose: false,
                    },
                )
                .await?;

            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|duration| u64::try_from(duration.as_millis()).ok());

            let declared = response.capabilities.as_deref();
            Ok(ModelCapabilities::new(
                profile.provider_id().clone(),
                profile.model_id().clone(),
                profile.revision().map(str::to_owned),
                now,
                capability_status(declared, "completion"),
                // Ollama's model metadata does not declare streaming as a
                // per-model capability; keep it unknown instead of guessing.
                CapabilityStatus::Unknown,
                capability_status(declared, "tools"),
                // Structured output is a request/API feature, not evidence
                // that this exact model is able to comply with a schema.
                CapabilityStatus::Unknown,
                capability_status(declared, "vision"),
                // The local endpoint's cancellation semantics are not
                // verified here. Do not advertise confirmed cancellation.
                CapabilityStatus::Unknown,
            ))
        })
    }
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    #[serde(default)]
    models: Vec<OllamaModelRecord>,
}

#[derive(Debug, Deserialize)]
struct OllamaModelRecord {
    name: String,
    model: Option<String>,
    digest: Option<String>,
}

#[derive(Debug, Serialize)]
struct OllamaShowRequest<'a> {
    model: &'a str,
    verbose: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaShowResponse {
    capabilities: Option<Vec<String>>,
}

fn profile_from_tag(
    model: OllamaModelRecord,
    provider_id: &ProviderId,
) -> Result<ModelProfile, ProviderOperationError> {
    let model_id = model
        .model
        .filter(|model_id| !model_id.trim().is_empty())
        .unwrap_or_else(|| model.name.clone());

    ModelProfile::new(
        provider_id.clone(),
        ModelId::new(model_id).map_err(|_| ProviderOperationError::Validation)?,
        model.name,
        model.digest,
        ModelAvailability::Installed,
    )
    .map_err(|_| ProviderOperationError::Validation)
}

fn capability_status(declared: Option<&[String]>, capability: &str) -> CapabilityStatus {
    match declared {
        Some(capabilities) if capabilities.iter().any(|item| item == capability) => {
            CapabilityStatus::Supported
        }
        Some(_) => CapabilityStatus::Unsupported,
        None => CapabilityStatus::Unknown,
    }
}

fn classify_http_status(status: StatusCode) -> ProviderOperationError {
    match status {
        StatusCode::REQUEST_TIMEOUT | StatusCode::GATEWAY_TIMEOUT => {
            ProviderOperationError::Timeout
        }
        StatusCode::UNAUTHORIZED => ProviderOperationError::Authentication,
        StatusCode::FORBIDDEN => ProviderOperationError::Authorization,
        StatusCode::TOO_MANY_REQUESTS => ProviderOperationError::RateLimited,
        StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND | StatusCode::UNPROCESSABLE_ENTITY => {
            ProviderOperationError::Validation
        }
        status if status.is_server_error() => ProviderOperationError::Provider,
        _ => ProviderOperationError::Provider,
    }
}

fn classify_transport_error(error: impl std::fmt::Display) -> ProviderOperationError {
    // Only classify a bounded error label. The underlying error string is never
    // returned or logged, because transport implementations may include URLs.
    let label = error.to_string().to_ascii_lowercase();
    if label.contains("timeout") || label.contains("timed out") {
        ProviderOperationError::Timeout
    } else {
        ProviderOperationError::Network
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_response_enumerates_installed_models_and_keeps_exact_tags() {
        let response = r#"{
            "models": [
                {
                    "name": "qwen3.5:2b",
                    "model": "qwen3.5:2b",
                    "digest": "sha256:abc123"
                },
                {
                    "name": "llama3.2:latest",
                    "model": "llama3.2:latest",
                    "digest": "sha256:def456"
                }
            ]
        }"#;

        let parsed: OllamaTagsResponse = serde_json::from_str(response).unwrap();
        let provider_id = ProviderId::new(PROVIDER_ID).unwrap();
        let profiles: Vec<_> = parsed
            .models
            .into_iter()
            .map(|model| profile_from_tag(model, &provider_id).unwrap())
            .collect();

        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].model_id().as_str(), "qwen3.5:2b");
        assert_eq!(profiles[0].revision(), Some("sha256:abc123"));
        assert_eq!(profiles[1].model_id().as_str(), "llama3.2:latest");
    }

    #[test]
    fn model_metadata_does_not_promote_undeclared_capabilities() {
        let declared = vec!["completion".to_owned(), "vision".to_owned()];
        assert_eq!(
            capability_status(Some(&declared), "completion"),
            CapabilityStatus::Supported
        );
        assert_eq!(
            capability_status(Some(&declared), "tools"),
            CapabilityStatus::Unsupported
        );
        assert_eq!(capability_status(None, "tools"), CapabilityStatus::Unknown);
    }

    #[test]
    fn http_statuses_are_normalized_without_exposing_response_body() {
        assert_eq!(
            classify_http_status(StatusCode::UNAUTHORIZED),
            ProviderOperationError::Authentication
        );
        assert_eq!(
            classify_http_status(StatusCode::FORBIDDEN),
            ProviderOperationError::Authorization
        );
        assert_eq!(
            classify_http_status(StatusCode::REQUEST_TIMEOUT),
            ProviderOperationError::Timeout
        );
        assert_eq!(
            classify_http_status(StatusCode::GATEWAY_TIMEOUT),
            ProviderOperationError::Timeout
        );
        assert_eq!(
            classify_http_status(StatusCode::TOO_MANY_REQUESTS),
            ProviderOperationError::RateLimited
        );
        assert_eq!(
            classify_http_status(StatusCode::BAD_REQUEST),
            ProviderOperationError::Validation
        );
        assert_eq!(
            classify_http_status(StatusCode::NOT_FOUND),
            ProviderOperationError::Validation
        );
        assert_eq!(
            classify_http_status(StatusCode::INTERNAL_SERVER_ERROR),
            ProviderOperationError::Provider
        );
    }

    #[test]
    fn transport_failures_are_classified_without_returning_raw_error_text() {
        assert_eq!(
            classify_transport_error("request timed out"),
            ProviderOperationError::Timeout
        );
        assert_eq!(
            classify_transport_error("connection reset by peer"),
            ProviderOperationError::Network
        );
        assert_eq!(
            classify_transport_error("provider returned an opaque failure"),
            ProviderOperationError::Network
        );
    }
}
