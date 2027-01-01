//! Fronteira de adaptadores concretos da Capri.
//!
//! Este crate implementa adapters de I/O. O domínio permanece sem I/O,
//! e a camada de apresentação injeta as dependências por composição.

#![forbid(unsafe_code)]

pub mod local_ollama_http_client;
pub mod ollama;
pub mod provider_configuration_file;

#[cfg(windows)]
pub mod windows_credential_store;
