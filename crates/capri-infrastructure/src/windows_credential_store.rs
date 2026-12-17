//! Windows Credential Manager adapter.
//!
//! Every write specifies the approved Local persistence modifier. No default
//! store persistence or plaintext fallback is allowed.

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

use capri_application::secret_store::{
    SecretReference, SecretStoreError, SecretStorePort, SecretValue,
};
use keyring_core::{error::Error as KeyringError, Entry};
use windows_native_keyring_store::Store;

const SERVICE_NAME: &str = "Capri.ProviderSecret";
const PERSISTENCE_MODIFIERS: [(&str, &str); 1] = [("persistence", "Local")];
const MAX_CREDENTIAL_BLOB_BYTES: usize = 2_560;

static STORE_INITIALIZATION: OnceLock<Result<(), SecretStoreError>> = OnceLock::new();
static CREDENTIAL_OPERATIONS: Mutex<()> = Mutex::new(());

/// Adapter persistente para o Windows Credential Manager Generic Credentials.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsCredentialStore;

impl WindowsCredentialStore {
    pub fn new() -> Self {
        Self
    }

    fn initialize_store() -> Result<(), SecretStoreError> {
        match STORE_INITIALIZATION.get_or_init(|| {
            let store = Store::new().map_err(map_keyring_error)?;
            // The store is installed once at process startup/first use. Entry
            // modifiers still explicitly set Local on each credential write.
            keyring_core::set_default_store(store);
            Ok(())
        }) {
            Ok(()) => Ok(()),
            Err(error) => Err(*error),
        }
    }

    fn with_entry<T>(
        reference: &SecretReference,
        operation: impl FnOnce(&Entry) -> Result<T, SecretStoreError>,
    ) -> Result<T, SecretStoreError> {
        Self::initialize_store()?;
        let _guard = CREDENTIAL_OPERATIONS
            .lock()
            .map_err(|_| SecretStoreError::Internal)?;

        let modifiers = HashMap::from(PERSISTENCE_MODIFIERS);
        let entry = Entry::new_with_modifiers(SERVICE_NAME, reference.as_str(), &modifiers)
            .map_err(map_keyring_error)?;
        operation(&entry)
    }
}

impl SecretStorePort for WindowsCredentialStore {
    fn store_secret(
        &self,
        reference: &SecretReference,
        secret: &SecretValue,
    ) -> Result<(), SecretStoreError> {
        let encoded_bytes = secret.expose_secret().encode_utf16().count() * 2;
        if encoded_bytes == 0 || encoded_bytes > MAX_CREDENTIAL_BLOB_BYTES {
            return Err(SecretStoreError::TooLong);
        }

        Self::with_entry(reference, |entry| {
            entry
                .set_password(secret.expose_secret())
                .map_err(map_keyring_error)?;

            // Verify the actual persisted metadata. If the backend does not
            // report Local, delete the entry and fail closed.
            let attributes = match entry.get_attributes() {
                Ok(attributes) => attributes,
                Err(error) => {
                    let _ = entry.delete_credential();
                    return Err(map_keyring_error(error));
                }
            };
            if attributes
                .get("persistence")
                .is_none_or(|value| !value.eq_ignore_ascii_case("Local"))
            {
                let _ = entry.delete_credential();
                return Err(SecretStoreError::Unsupported);
            }

            Ok(())
        })
    }

    fn retrieve_secret(
        &self,
        reference: &SecretReference,
    ) -> Result<SecretValue, SecretStoreError> {
        Self::with_entry(reference, |entry| {
            let password = entry.get_password().map_err(map_keyring_error)?;
            SecretValue::new(password).map_err(|_| SecretStoreError::Internal)
        })
    }

    fn delete_secret(
        &self,
        reference: &SecretReference,
    ) -> Result<(), SecretStoreError> {
        Self::with_entry(reference, |entry| {
            entry.delete_credential().map_err(map_keyring_error)
        })
    }
}

fn map_keyring_error(error: KeyringError) -> SecretStoreError {
    match error {
        KeyringError::NoEntry => SecretStoreError::NotFound,
        KeyringError::NoStorageAccess(_) => SecretStoreError::AccessDenied,
        KeyringError::TooLong(_, _) => SecretStoreError::TooLong,
        KeyringError::NotSupportedByStore(_) => SecretStoreError::Unsupported,
        KeyringError::Invalid(_, _) => SecretStoreError::InvalidReference,
        KeyringError::PlatformFailure(_) => SecretStoreError::Unavailable,
        _ => SecretStoreError::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_REFERENCE_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_reference() -> SecretReference {
        let counter = TEST_REFERENCE_COUNTER.fetch_add(1, Ordering::Relaxed);
        SecretReference::new(format!("ci-{}-{counter}", std::process::id())).unwrap()
    }

    #[test]
    fn stores_and_reads_credentials_with_local_machine_persistence() {
        let store = WindowsCredentialStore::new();
        let reference = unique_reference();
        let first = SecretValue::new("capri-ci-dummy-secret".to_owned()).unwrap();

        store.store_secret(&reference, &first).unwrap();

        let retrieved = store.retrieve_secret(&reference).unwrap();
        assert_eq!(retrieved.expose_secret(), "capri-ci-dummy-secret");

        // Inspect the actual Windows credential metadata. The wrapper exposes
        // Local for CRED_PERSIST_LOCAL_MACHINE.
        WindowsCredentialStore::with_entry(&reference, |entry| {
            let attributes = entry.get_attributes().map_err(map_keyring_error)?;
            assert_eq!(
                attributes.get("persistence").map(String::as_str),
                Some("Local")
            );
            Ok(())
        })
        .unwrap();

        store.delete_secret(&reference).unwrap();
        assert!(matches!(
            store.retrieve_secret(&reference),
            Err(SecretStoreError::NotFound)
        ));
    }

    #[test]
    fn updates_credentials_without_changing_the_persistence_policy() {
        let store = WindowsCredentialStore::new();
        let reference = unique_reference();
        let first = SecretValue::new("first-dummy-value".to_owned()).unwrap();
        let second = SecretValue::new("second-dummy-value".to_owned()).unwrap();

        store.store_secret(&reference, &first).unwrap();
        store.store_secret(&reference, &second).unwrap();

        let retrieved = store.retrieve_secret(&reference).unwrap();
        assert_eq!(retrieved.expose_secret(), "second-dummy-value");

        WindowsCredentialStore::with_entry(&reference, |entry| {
            let attributes = entry.get_attributes().map_err(map_keyring_error)?;
            if attributes
                .get("persistence")
                .is_none_or(|value| !value.eq_ignore_ascii_case("Local"))
            {
                return Err(SecretStoreError::Unsupported);
            }
            Ok(())
        })
        .unwrap();

        store.delete_secret(&reference).unwrap();
    }

    #[test]
    fn rejects_empty_and_over_limit_secrets_before_writing() {
        let store = WindowsCredentialStore::new();
        let reference = unique_reference();
        let oversized = "x".repeat((MAX_CREDENTIAL_BLOB_BYTES / 2) + 1);
        let secret = SecretValue::new(oversized).unwrap();

        assert_eq!(
            store.store_secret(&reference, &secret),
            Err(SecretStoreError::TooLong)
        );
        assert!(matches!(
            store.retrieve_secret(&reference),
            Err(SecretStoreError::NotFound)
        ));
    }
}
