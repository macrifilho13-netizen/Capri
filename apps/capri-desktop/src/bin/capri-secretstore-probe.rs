//! CLI probe used to verify Credential Manager data across new logon tokens.

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use capri_application::secret_store::{
        SecretReference, SecretStoreError, SecretStorePort, SecretValue,
    };
    use capri_infrastructure::windows_credential_store::WindowsCredentialStore;
    use std::{env, process::ExitCode};

    const DUMMY_SECRET: &str = "capri-ci-dummy-logon-persistence-value";

    fn run() -> Result<(), String> {
        let mut args = env::args().skip(1);
        let operation = args.next().ok_or_else(|| "operation missing".to_owned())?;
        let raw_reference = args.next().ok_or_else(|| "reference missing".to_owned())?;
        let reference =
            SecretReference::new(raw_reference).map_err(|_| "invalid reference".to_owned())?;
        let store = WindowsCredentialStore::new();

        match operation.as_str() {
            "store" => {
                let value = SecretValue::new(DUMMY_SECRET.to_owned())
                    .map_err(|_| "invalid dummy secret".to_owned())?;
                store
                    .store_secret(&reference, &value)
                    .map_err(|error| format!("store failed: {error:?}"))?;
                println!("PASS: dummy credential stored with Local persistence");
            }
            "verify" => {
                let value = store
                    .retrieve_secret(&reference)
                    .map_err(|error| format!("read in fresh logon failed: {error:?}"))?;
                if value.expose_secret() != DUMMY_SECRET {
                    return Err("retrieved value did not match test value".into());
                }
                println!("PASS: fresh authenticated process retrieved dummy credential");
            }
            "delete" => match store.delete_secret(&reference) {
                Ok(()) | Err(SecretStoreError::NotFound) => {
                    println!("PASS: dummy credential removed")
                }
                Err(error) => return Err(format!("delete failed: {error:?}")),
            },
            _ => return Err("operation must be store, verify or delete".into()),
        }
        Ok(())
    }

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("FAIL: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("Windows Credential Manager probe requires Windows.");
    std::process::ExitCode::FAILURE
}
