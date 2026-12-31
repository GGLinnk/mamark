use std::path::Path;

use super::{
    InitializeError,
    certificate::keystore_certificate,
    constants::{
        DEBUG_PASSWORD, GENERATION_PREFIX, IDENTITY, KEY_PARAMETERS, KEYSTORE_FILE, KEYTOOL,
    },
};
use crate::{
    digest::Sha256Digest,
    filesystem::{in_private_directory, read, try_exists, write_private},
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
    repository::containing_checkout,
};

/// Create the preview key, or reuse the one already there, and return its certificate digest.
///
/// # Arguments
///
/// `keystore` is absolute.
///
/// # Errors
///
/// The key would live in a source checkout, the existing file is unusable, or `keytool` fails.
pub fn initialize(
    runner: &dyn CommandRunner,
    keystore: &Path,
) -> Result<Sha256Digest, InitializeError> {
    if let Some(checkout) = containing_checkout(keystore)? {
        return Err(InitializeError::InsideCheckout { checkout });
    }
    // An existing identity is reused and never silently regenerated.
    if try_exists(keystore)? {
        return Ok(Sha256Digest::of(&keystore_certificate(runner, keystore)?));
    }
    in_private_directory(GENERATION_PREFIX, |staging| {
        let staged = staging.join(KEYSTORE_FILE);
        let generation = Invocation::new(KEYTOOL)
            .arguments(["-genkeypair", "-noprompt", "-keystore"])
            .argument(&staged)
            .arguments(IDENTITY)
            .arguments(["-keypass", DEBUG_PASSWORD])
            .arguments(KEY_PARAMETERS);
        checked_output(runner, &generation, FailureOutput::Withheld)?;
        let certificate = keystore_certificate(runner, &staged)?;
        // The folders of the destination appear only once there is a key to put in them.
        write_private(keystore, &read(&staged)?)?;
        Ok(Sha256Digest::of(&certificate))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{filesystem::resolve, process::ScriptedRunner};

    /// The workspace manifest and engine manifest of each layout a checkout can have.
    const LAYOUTS: [[&str; 2]; 3] = [
        ["Cargo.toml", "rust/crates/mamark-core/Cargo.toml"],
        ["rust/Cargo.toml", "rust/crates/mamark-core/Cargo.toml"],
        ["Cargo.toml", "crates/mamark-core/Cargo.toml"],
    ];

    /// A folder the tool recognises as a mamark checkout.
    fn make_checkout(root: &Path) {
        std::fs::create_dir_all(root.join("rust/crates/mamark-core")).unwrap();
        std::fs::write(root.join("rust/crates/mamark-core/Cargo.toml"), "").unwrap();
    }

    #[test]
    fn a_key_inside_a_checkout_is_refused_before_any_program_runs() {
        let checkout = tempfile::tempdir().unwrap();
        make_checkout(checkout.path());
        let runner = ScriptedRunner::new([]);
        // Every part of a checkout: its root, both language trees and folders not created yet.
        for keystore in [
            "debug.keystore",
            "nested/missing/debug.keystore",
            "rust/debug.keystore",
            "rust/target/debug.keystore",
            "typescript/debug.keystore",
            "typescript/apps/mamark/debug.keystore",
        ] {
            let keystore = checkout.path().join(keystore);
            let error = initialize(&runner, &keystore).unwrap_err();
            assert!(matches!(error, InitializeError::InsideCheckout { .. }), "{error}");
            assert!(!keystore.exists());
        }
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn a_key_is_refused_in_a_checkout_of_every_layout() {
        for layout in LAYOUTS {
            let checkout = tempfile::tempdir().unwrap();
            for manifest in layout {
                let manifest = checkout.path().join(manifest);
                std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
                std::fs::write(manifest, "").unwrap();
            }
            let root = resolve(checkout.path()).unwrap();
            let runner = ScriptedRunner::new([]);
            for keystore in ["key.bin", "docs/new/key.bin", "rust/key.bin", "crates/key.bin"] {
                let keystore = checkout.path().join(keystore);
                let error = initialize(&runner, &keystore).unwrap_err();
                let InitializeError::InsideCheckout { checkout: found } = &error else {
                    panic!("{layout:?}: {error}");
                };
                assert_eq!(found, &root, "{layout:?}");
                assert!(!keystore.exists());
            }
            assert!(runner.calls().is_empty());
        }
    }

    #[test]
    fn a_failed_generation_leaves_no_folder_behind() {
        let parent = tempfile::tempdir().unwrap();
        let keystore = parent.path().join("new/nested/debug.keystore");
        let runner = ScriptedRunner::new([ScriptedRunner::failing(1, "")]);
        assert!(initialize(&runner, &keystore).is_err());
        assert!(!parent.path().join("new").exists());
    }

    /// Spellings the case-insensitive filesystem of Windows and macOS takes for the checkout.
    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn no_spelling_of_a_checkout_path_escapes_the_refusal() {
        let parent = tempfile::tempdir().unwrap();
        let checkout = parent.path().join("Checkout");
        make_checkout(&checkout);
        let long = ["long-folder-name-that-repeats"; 10].join("/");
        let mut spellings = vec![
            "CHECKOUT/audit.keystore".to_owned(),
            "checkout/RUST/audit.keystore".to_owned(),
            "checkout/Rust/CRATES/audit.keystore".to_owned(),
            "checkout/TypeScript/audit.keystore".to_owned(),
            "checkout/newdir/audit.keystore".to_owned(),
            format!("Checkout/{long}/audit.keystore"),
        ];
        if cfg!(windows) {
            spellings.push("Checkout/aux.keystore/audit.keystore".to_owned());
            spellings.push("Checkout./audit.keystore".to_owned());
        }
        for spelling in spellings {
            let runner = ScriptedRunner::new([]);
            let keystore = parent.path().join(&spelling);
            let error = initialize(&runner, &keystore).unwrap_err();
            assert!(matches!(error, InitializeError::InsideCheckout { .. }), "{spelling}: {error}");
            assert!(!checkout.join("newdir").exists(), "{spelling}: a folder was left behind");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_into_the_checkout_does_not_escape_the_refusal() {
        let checkout = tempfile::tempdir().unwrap();
        make_checkout(checkout.path());
        let outside = tempfile::tempdir().unwrap();
        let link = outside.path().join("debug.keystore");
        std::os::unix::fs::symlink(checkout.path().join("debug.keystore"), &link).unwrap();
        let error = initialize(&ScriptedRunner::new([]), &link).unwrap_err();
        assert!(matches!(error, InitializeError::InsideCheckout { .. }), "{error}");
    }
}
