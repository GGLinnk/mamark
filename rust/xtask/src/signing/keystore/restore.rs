use std::{fs, path::Path};

use base64::{Engine, engine::general_purpose::STANDARD};

use super::{
    RestoreError,
    certificate::{is_keystore_size, keystore_certificate},
    constants::{KEYSTORE_FILE, MAX_SECRET_BYTES, RESTORATION_PREFIX, SECRET},
    pinned_certificate::pinned_certificate,
};
use crate::{
    digest::Sha256Digest,
    environment::Environment,
    filesystem::{in_private_directory, try_exists, write_private},
    process::CommandRunner,
};

/// Write the pinned keystore of the Actions secret, after checking its certificate.
///
/// # Errors
///
/// The secret or the pin is missing or wrong, another keystore is in the way, or `keytool` fails.
pub fn restore(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    keystore: &Path,
) -> Result<Sha256Digest, RestoreError> {
    let secret = environment.optional(SECRET)?;
    let expected = pinned_certificate(environment)?;
    let Some(encoded) = secret else {
        return Err(RestoreError::MissingSecret);
    };
    if encoded.len() > MAX_SECRET_BYTES {
        return Err(RestoreError::OversizedSecret);
    }
    // The decoding error repeats bytes of the secret, so it is dropped, not kept as a source.
    let data = STANDARD.decode(&encoded).map_err(|_secret_bytes| RestoreError::NotBase64)?;
    let size = u64::try_from(data.len()).unwrap_or(u64::MAX);
    if !is_keystore_size(size) {
        return Err(RestoreError::Size { bytes: size });
    }
    in_private_directory(RESTORATION_PREFIX, |staging| {
        let staged = staging.join(KEYSTORE_FILE);
        write_private(&staged, &data)?;
        let actual = Sha256Digest::of(&keystore_certificate(runner, &staged)?);
        if actual != expected {
            return Err(RestoreError::PinMismatch);
        }
        // A dangling link does not exist when followed, so it is looked for on its own.
        let is_link = fs::symlink_metadata(keystore).is_ok_and(|metadata| metadata.is_symlink());
        if try_exists(keystore)? || is_link {
            if Sha256Digest::of(&keystore_certificate(runner, keystore)?) != expected {
                return Err(RestoreError::DifferentKeystore);
            }
        } else {
            write_private(keystore, &data)?;
        }
        Ok(actual)
    })
}

#[cfg(test)]
mod tests {
    use super::{
        super::constants::{MAX_KEYSTORE_BYTES, PIN},
        *,
    };
    use crate::{process::ScriptedRunner, process::SystemRunner, signing::initialize};

    const KEY: &[u8] = b"private-test-data";

    fn pin_of(certificate: &[u8]) -> String {
        Sha256Digest::of(certificate).to_string()
    }

    #[test]
    fn no_ephemeral_key_when_secrets_are_missing() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("debug.keystore");
        let runner = ScriptedRunner::new([]);
        assert!(restore(&runner, &[], &output).is_err());
        let pin = "ab".repeat(32);
        let error = restore(&runner, &[(PIN, pin.as_str())], &output).unwrap_err();
        assert!(matches!(error, RestoreError::MissingSecret), "{error}");
        assert!(!output.exists());
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn an_invalid_or_oversized_secret_is_refused_without_being_quoted() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("debug.keystore");
        let runner = ScriptedRunner::new([]);
        let pin = "ab".repeat(32);
        let refused = |secret: &str| {
            restore(&runner, &[(PIN, pin.as_str()), (SECRET, secret)], &output).unwrap_err()
        };
        let error = refused("c2VjcmV0\n");
        assert!(matches!(error, RestoreError::NotBase64), "{error}");
        assert!(!format!("{error} {error:?}").contains("c2VjcmV0"));
        let oversized = "A".repeat(MAX_SECRET_BYTES + 1);
        assert!(matches!(refused(&oversized), RestoreError::OversizedSecret));
        assert!(!output.exists());
    }

    #[test]
    fn a_secret_that_decodes_to_more_than_a_keystore_is_refused_before_it_is_written() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("debug.keystore");
        let runner = ScriptedRunner::new([]);
        let pin = "ab".repeat(32);
        // Its text stays within the limit of a secret.
        let secret = STANDARD.encode(vec![0; usize::try_from(MAX_KEYSTORE_BYTES).unwrap() + 1]);
        assert!(secret.len() <= MAX_SECRET_BYTES);
        let variables = [(PIN, pin.as_str()), (SECRET, secret.as_str())];
        let error = restore(&runner, &variables, &output).unwrap_err();
        assert!(
            matches!(error, RestoreError::Size { bytes } if bytes > MAX_KEYSTORE_BYTES),
            "{error}"
        );
        assert!(runner.calls().is_empty());
        assert!(!output.exists());
    }

    #[test]
    fn a_different_local_keystore_is_never_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("debug.keystore");
        fs::write(&output, b"another identity").unwrap();
        let answers = [
            b"PrivateKeyEntry".as_slice(),
            b"pinned certificate",
            b"PrivateKeyEntry",
            b"other certificate",
        ];
        let runner = ScriptedRunner::new(answers.map(ScriptedRunner::succeeding));
        let secret = STANDARD.encode(KEY);
        let pin = pin_of(b"pinned certificate");
        let variables = [(PIN, pin.as_str()), (SECRET, secret.as_str())];
        let error = restore(&runner, &variables, &output).unwrap_err();
        assert!(matches!(error, RestoreError::DifferentKeystore), "{error}");
        assert_eq!(fs::read(&output).unwrap(), b"another identity");
    }

    /// Needs the JDK `keytool` on `PATH`.
    #[test]
    fn real_keystore_survives_two_clean_build_homes() {
        let directory = tempfile::tempdir().unwrap();
        let original = directory.path().join("owner/debug.keystore");
        let runner = SystemRunner::default();
        let expected = initialize(&runner, &original).unwrap();
        let snapshot = fs::read(&original).unwrap();
        assert_eq!(initialize(&runner, &original).unwrap(), expected);
        assert_eq!(fs::read(&original).unwrap(), snapshot);

        let secret = STANDARD.encode(&snapshot);
        let pin = expected.to_string();
        let variables = [(SECRET, secret.as_str()), (PIN, pin.as_str())];
        for runner_home in ["runner-a", "runner-b"] {
            let destination = directory.path().join(runner_home).join(".android/debug.keystore");
            assert_eq!(restore(&runner, &variables, &destination).unwrap(), expected);
            assert_eq!(restore(&runner, &variables, &destination).unwrap(), expected);
            assert_eq!(fs::read(&destination).unwrap(), snapshot);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(&destination).unwrap().permissions().mode();
                assert_eq!(mode & 0o777, 0o600);
            }
        }

        let wrong_pin = "ab".repeat(32);
        let variables = [(SECRET, secret.as_str()), (PIN, wrong_pin.as_str())];
        let output = directory.path().join("wrong/debug.keystore");
        let error = restore(&runner, &variables, &output).unwrap_err();
        assert!(matches!(error, RestoreError::PinMismatch), "{error}");
        assert!(!output.exists());
    }
}
