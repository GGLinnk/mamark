use std::{fs, io, path::Path};

use super::{
    KeystoreError,
    constants::{IDENTITY, KEYTOOL, MAX_KEYSTORE_BYTES},
};
use crate::process::{CommandRunner, FailureOutput, Invocation, checked_output};

/// Public certificate of the private key in a keystore, in DER form.
///
/// # Errors
///
/// The file is not a regular keystore of the debug identity, or `keytool` fails.
pub fn keystore_certificate(
    runner: &dyn CommandRunner,
    keystore: &Path,
) -> Result<Vec<u8>, KeystoreError> {
    let path = keystore.to_path_buf();
    let metadata = fs::symlink_metadata(keystore).map_err(|source| match source.kind() {
        io::ErrorKind::NotFound => KeystoreError::Missing { path: path.clone() },
        _ => KeystoreError::Inspect { path: path.clone(), source },
    })?;
    if metadata.is_symlink() {
        return Err(KeystoreError::SymbolicLink { path });
    }
    if !metadata.is_file() {
        return Err(KeystoreError::NotRegularFile { path });
    }
    if !is_keystore_size(metadata.len()) {
        return Err(KeystoreError::Size { bytes: metadata.len() });
    }
    let listing =
        checked_output(runner, &keytool(keystore, ["-list", "-v"]), FailureOutput::Withheld)?;
    if !String::from_utf8_lossy(&listing).contains("PrivateKeyEntry") {
        return Err(KeystoreError::NoPrivateKey);
    }
    let export = keytool(keystore, ["-exportcert"]);
    Ok(checked_output(runner, &export, FailureOutput::Withheld)?)
}

/// Whether a keystore of that many bytes is neither empty nor implausibly large.
pub fn is_keystore_size(bytes: u64) -> bool {
    (1..=MAX_KEYSTORE_BYTES).contains(&bytes)
}

/// A `keytool` call on the debug identity of a keystore, answering in English.
fn keytool<const COUNT: usize>(keystore: &Path, action: [&str; COUNT]) -> Invocation<'static> {
    Invocation::new(KEYTOOL)
        .arguments(["-J-Duser.language=en", "-J-Duser.country=US"])
        .arguments(action)
        .argument("-keystore")
        .argument(keystore)
        .arguments(IDENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{filesystem::link_file, process::ScriptedRunner};

    #[test]
    fn a_keystore_without_its_private_key_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let keystore = directory.path().join("public.keystore");
        fs::write(&keystore, b"public certificate only").unwrap();
        let runner = ScriptedRunner::new([ScriptedRunner::succeeding("trustedCertEntry")]);
        let error = keystore_certificate(&runner, &keystore).unwrap_err();
        assert!(matches!(error, KeystoreError::NoPrivateKey), "{error}");
        assert_eq!(runner.calls().len(), 1, "no certificate is exported from a refused keystore");
    }

    #[test]
    fn a_symbolic_link_to_a_keystore_never_reaches_keytool() {
        let directory = tempfile::tempdir().unwrap();
        let keystore = directory.path().join("real.keystore");
        fs::write(&keystore, b"private key").unwrap();
        let link = directory.path().join("debug.keystore");
        link_file(&keystore, &link);
        let runner = ScriptedRunner::new([]);
        let error = keystore_certificate(&runner, &link).unwrap_err();
        assert!(matches!(error, KeystoreError::SymbolicLink { .. }), "{error}");
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn empty_oversized_and_absent_keystores_never_reach_keytool() {
        let directory = tempfile::tempdir().unwrap();
        let runner = ScriptedRunner::new([]);
        let keystore = directory.path().join("debug.keystore");
        let refused = |keystore: &Path| keystore_certificate(&runner, keystore).unwrap_err();
        assert!(matches!(refused(&keystore), KeystoreError::Missing { .. }));
        assert!(matches!(refused(directory.path()), KeystoreError::NotRegularFile { .. }));
        fs::write(&keystore, []).unwrap();
        assert!(matches!(refused(&keystore), KeystoreError::Size { bytes: 0 }));
        let size = usize::try_from(MAX_KEYSTORE_BYTES).unwrap() + 1;
        fs::write(&keystore, vec![0; size]).unwrap();
        assert!(matches!(refused(&keystore), KeystoreError::Size { .. }));
    }
}
