use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, de::DeserializeOwned};

use super::{
    Listing, UploadError,
    certificate::keystore_certificate,
    constants::{PIN, SECRET},
};
use crate::{
    digest::Sha256Digest,
    filesystem::read,
    github::{GH, RepositoryName},
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
};

/// One entry of `gh variable list`.
#[derive(Deserialize)]
struct Variable {
    name: String,
    value: String,
}

/// One entry of `gh secret list`, which never carries a value.
#[derive(Deserialize)]
struct Secret {
    name: String,
}

/// Store the keystore as an Actions secret and pin its certificate, never rotating an identity.
///
/// # Errors
///
/// The repository already holds another or an unpinned identity, or a program fails.
pub fn upload(
    runner: &dyn CommandRunner,
    keystore: &Path,
    repository: &str,
) -> Result<Sha256Digest, UploadError> {
    let repository = RepositoryName::parse(repository)?;
    let digest = Sha256Digest::of(&keystore_certificate(runner, keystore)?);
    let variables: Vec<Variable> = list(runner, &repository, Listing::Variables, "name,value")?;
    let secrets: Vec<Secret> = list(runner, &repository, Listing::Secrets, "name")?;
    let pinned = variables.into_iter().find(|variable| variable.name == PIN);
    match pinned {
        Some(variable) => {
            if Sha256Digest::parse_fingerprint(&variable.value)? != digest {
                return Err(UploadError::IdentityMismatch);
            }
        }
        None if secrets.iter().any(|secret| secret.name == SECRET) => {
            return Err(UploadError::UnpinnedSecret);
        }
        None => {}
    }
    // A partially failed upload can be retried with the same key, never a new one.
    let pin = digest.to_string();
    let set_pin = Invocation::new(GH)
        .arguments([Listing::Variables.command(), "set", PIN])
        .arguments(["--repo", repository.as_str(), "--body"])
        .argument(&pin);
    checked_output(runner, &set_pin, FailureOutput::Withheld)?;
    // The private key travels on standard input only.
    let encoded = STANDARD.encode(read(keystore)?);
    let set_secret = Invocation::new(GH)
        .arguments([Listing::Secrets.command(), "set", SECRET, "--repo", repository.as_str()])
        .input(encoded.as_bytes());
    checked_output(runner, &set_secret, FailureOutput::Withheld)?;
    Ok(digest)
}

/// Entries of `gh variable list` or `gh secret list`.
fn list<T: DeserializeOwned>(
    runner: &dyn CommandRunner,
    repository: &RepositoryName<'_>,
    listing: Listing,
    fields: &str,
) -> Result<Vec<T>, UploadError> {
    let request = Invocation::new(GH).arguments([
        listing.command(),
        "list",
        "--repo",
        repository.as_str(),
        "--json",
        fields,
    ]);
    let output = checked_output(runner, &request, FailureOutput::Withheld)?;
    serde_json::from_slice(&output).map_err(|source| UploadError::Listing { listing, source })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::ScriptedRunner;

    const CERTIFICATE: &[u8] = b"public-test-certificate";

    fn keystore() -> (tempfile::TempDir, std::path::PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("debug.keystore");
        std::fs::write(&path, b"private-test-data").unwrap();
        (directory, path)
    }

    /// Answers of `keytool -list` and `-exportcert`, then of the given `gh` calls.
    fn runner(variables: &str, secrets: &str, writes: usize) -> ScriptedRunner {
        let answers = [b"PrivateKeyEntry".to_vec(), CERTIFICATE.to_vec()]
            .into_iter()
            .chain([variables.into(), secrets.into()])
            .chain(std::iter::repeat_n(Vec::new(), writes));
        ScriptedRunner::new(answers.map(ScriptedRunner::succeeding))
    }

    #[test]
    fn secret_upload_refuses_rotation_and_keeps_payload_off_arguments() {
        let (_directory, keystore) = keystore();
        let other_pin = format!(r#"[{{"name":"{PIN}","value":"{}"}}]"#, "ab".repeat(32));
        let refusing = runner(&other_pin, "[]", 0);
        let error = upload(&refusing, &keystore, "GGLinnk/mamark").unwrap_err();
        assert!(matches!(error, UploadError::IdentityMismatch), "{error}");
        assert_eq!(refusing.calls().len(), 4, "keytool twice and the two listings, no write");

        let accepting = runner("[]", "[]", 2);
        let digest = upload(&accepting, &keystore, "GGLinnk/mamark").unwrap();
        assert_eq!(digest, Sha256Digest::of(CERTIFICATE));
        let calls = accepting.calls();
        let last = calls.last().unwrap();
        let encoded = STANDARD.encode(b"private-test-data");
        assert_eq!(last.command_line()[..3], ["gh", "secret", "set"]);
        assert!(!last.command_line().join(" ").contains(&encoded));
        assert_eq!(last.input.as_deref(), Some(encoded.as_bytes()));
    }

    #[test]
    fn an_unpinned_existing_secret_is_never_overwritten() {
        let (_directory, keystore) = keystore();
        let runner = runner("[]", &format!(r#"[{{"name":"{SECRET}"}}]"#), 0);
        let error = upload(&runner, &keystore, "GGLinnk/mamark").unwrap_err();
        assert!(matches!(error, UploadError::UnpinnedSecret), "{error}");
        assert_eq!(runner.calls().len(), 4);
    }

    #[test]
    fn a_malformed_repository_runs_nothing() {
        let (_directory, keystore) = keystore();
        let runner = ScriptedRunner::new([]);
        assert!(upload(&runner, &keystore, "mamark").is_err());
        assert!(runner.calls().is_empty());
    }
}
