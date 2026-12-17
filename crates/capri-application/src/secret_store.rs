//! Contrato da camada de aplicação para segredos protegidos.
//!
//! Valores secretos não implementam Clone nem Debug com conteúdo. O valor em
//! memória é zerado na destruição; a referência opaca é segura para persistir
//! em configuração, mas nunca contém o segredo.

use std::fmt;
use zeroize::Zeroize;

/// Referência opaca para um segredo guardado em um SecretStore.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SecretReference(String);

impl SecretReference {
    pub fn new(value: impl Into<String>) -> Result<Self, SecretStoreError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(SecretStoreError::InvalidReference);
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretReference([opaque])")
    }
}

/// Segredo temporário em memória; nunca deve ser serializado nem logado.
pub struct SecretValue(String);

impl SecretValue {
    pub fn new(value: String) -> Result<Self, SecretStoreError> {
        if value.is_empty() {
            return Err(SecretStoreError::EmptySecret);
        }
        Ok(Self(value))
    }

    /// Acesso transitório requerido pelo adapter de transporte/armazenamento.
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretValue([REDACTED])")
    }
}

impl Drop for SecretValue {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// Erros públicos sanitizados; nenhum texto bruto de backend é propagado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretStoreError {
    InvalidReference,
    EmptySecret,
    NotFound,
    AccessDenied,
    TooLong,
    Unsupported,
    Unavailable,
    Internal,
}

/// Port síncrono de armazenamento seguro; implementações devem serializar
/// operações sobre uma mesma referência quando o backend não garante ordem.
pub trait SecretStorePort: Send + Sync {
    fn store_secret(
        &self,
        reference: &SecretReference,
        secret: &SecretValue,
    ) -> Result<(), SecretStoreError>;

    fn retrieve_secret(&self, reference: &SecretReference)
    -> Result<SecretValue, SecretStoreError>;

    fn delete_secret(&self, reference: &SecretReference) -> Result<(), SecretStoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_are_opaque_bounded_identifiers() {
        assert!(SecretReference::new("provider-main-token_01").is_ok());
        assert_eq!(
            SecretReference::new("token with spaces"),
            Err(SecretStoreError::InvalidReference)
        );
        assert_eq!(
            SecretReference::new("provider/token"),
            Err(SecretStoreError::InvalidReference)
        );
    }

    #[test]
    fn secret_debug_output_is_redacted() {
        let secret = SecretValue::new("example-test-secret".to_owned()).unwrap();
        assert_eq!(format!("{secret:?}"), "SecretValue([REDACTED])");
        assert!(!format!("{secret:?}").contains("example-test-secret"));
    }

    #[test]
    fn secret_reference_debug_output_does_not_reveal_the_reference() {
        let reference = SecretReference::new("provider-production-token-reference").unwrap();
        let debug = format!("{reference:?}");

        assert_eq!(debug, "SecretReference([opaque])");
        assert!(!debug.contains("provider-production-token-reference"));
    }
}
