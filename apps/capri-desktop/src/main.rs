//! Entry point e composition root do binário desktop Capri.

#![forbid(unsafe_code)]

use std::sync::Arc;

use capri_application::provider_presentation::ProviderModelController;
use capri_domain::providers::ProviderId;
use capri_infrastructure::{
    local_ollama_http_client::LocalOllamaHttpClient, ollama::OllamaProviderAdapter,
};

fn main() {
    let provider_id = ProviderId::new("ollama").expect("static Ollama provider id");
    let provider = Arc::new(ProviderModelController::new(
        OllamaProviderAdapter::new(Arc::new(LocalOllamaHttpClient::new())),
        provider_id,
    ));
    capri_desktop::run_with_provider(provider);
}
