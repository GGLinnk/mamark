use std::{
    collections::BTreeSet,
    fs::File,
    io,
    path::{Path, PathBuf},
};

use serde::Serialize;

use super::{
    ApkReport, StageError,
    abi::Abi,
    constants::{CERTIFICATE_FILE, MANIFEST_FILE},
    inspect_apk::inspect_apk,
};
use crate::{
    digest::Sha256Digest,
    environment::Environment,
    filesystem::{FilesystemError, create_directories, create_new, read, walk, write},
    json::{Layout, document},
    process::CommandRunner,
    signing::{
        keystore::{keystore_certificate, pinned_certificate},
        version::AndroidOverride,
    },
};

/// Inputs and destination of one verification.
pub struct StageRequest<'paths> {
    pub apks: &'paths Path,
    pub build_tools: &'paths Path,
    pub config: &'paths Path,
    pub keystore: &'paths Path,
    pub output: &'paths Path,
}

/// A staged APK, as the signing manifest lists it.
#[derive(Debug, Serialize)]
pub struct StagedApk {
    #[serde(flatten)]
    pub report: ApkReport,
    pub file: String,
    pub sha256: Sha256Digest,
}

/// Verify every APK, then stage them with the signing manifest and the public certificate.
///
/// # Errors
///
/// The keystore does not match the pin, an APK fails a check, or an architecture is missing.
pub fn verify_and_stage(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    request: &StageRequest<'_>,
) -> Result<Vec<StagedApk>, StageError> {
    let pin = pinned_certificate(environment)?;
    let certificate = keystore_certificate(runner, request.keystore)?;
    if Sha256Digest::of(&certificate) != pin {
        return Err(StageError::PinMismatch);
    }
    let config: AndroidOverride = serde_json::from_slice(&read(request.config)?)
        .map_err(|source| StageError::Config { path: request.config.to_path_buf(), source })?;
    let version_code = config.bundle.android.version_code;
    let apks = find_apks(request.apks)?;
    if apks.is_empty() {
        return Err(StageError::NoApk);
    }
    // Every APK is verified before anything is staged for publication.
    let inspected = apks
        .into_iter()
        .map(|apk| {
            let report = inspect_apk(runner, &apk, request.build_tools, pin, version_code)?;
            Ok((apk, report))
        })
        .collect::<Result<Vec<_>, StageError>>()?;
    let covered: BTreeSet<Abi> =
        inspected.iter().flat_map(|(_, report)| &report.abis).copied().collect();
    if covered.len() != Abi::ALL.len() {
        return Err(StageError::MissingArchitecture);
    }
    create_directories(request.output)?;
    let staged = inspected
        .into_iter()
        .map(|(apk, report)| stage(&apk, report, request.output))
        .collect::<Result<Vec<_>, _>>()?;
    let manifest = document(&staged, Layout::Indented).map_err(StageError::Encode)?;
    write(&request.output.join(MANIFEST_FILE), manifest)?;
    // The certificate is public; the private key never enters the output.
    write(&request.output.join(CERTIFICATE_FILE), &certificate)?;
    Ok(staged)
}

/// Every entry named `*.apk` below a directory, each of which must be a file.
fn find_apks(directory: &Path) -> Result<Vec<PathBuf>, StageError> {
    walk(directory)?
        .into_iter()
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".apk"))
        .map(walkdir::DirEntry::into_path)
        .map(|path| if path.is_file() { Ok(path) } else { Err(StageError::NotAFile { path }) })
        .collect()
}

/// Copy one verified APK under its download name, refusing a second APK of the same name.
fn stage(apk: &Path, report: ApkReport, output: &Path) -> Result<StagedApk, StageError> {
    let architecture = match report.abis.as_slice() {
        [only] => only.name(),
        _ => "universal",
    };
    let file = format!("mamark-android-{architecture}-debug.apk");
    let destination = output.join(&file);
    let mut target = create_new(&destination)?;
    let writing = |source| FilesystemError::Write { path: destination.clone(), source };
    let mut origin = File::open(apk)
        .map_err(|source| FilesystemError::Read { path: apk.to_path_buf(), source })?;
    io::copy(&mut origin, &mut target).map_err(writing)?;
    let sha256 = Sha256Digest::of_file(&destination)?;
    Ok(StagedApk { report, file, sha256 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{process::ScriptedRunner, signing::keystore::PIN};

    const CERTIFICATE: &[u8] = b"public certificate";

    struct Fixture {
        directory: tempfile::TempDir,
        pin: String,
    }

    impl Fixture {
        fn new(apks: &[&str]) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path();
            std::fs::create_dir_all(root.join("apks/release")).unwrap();
            for apk in apks {
                std::fs::write(root.join("apks/release").join(apk), apk).unwrap();
            }
            std::fs::write(root.join("debug.keystore"), b"key").unwrap();
            let config = r#"{"bundle":{"android":{"versionCode":100003101}}}"#;
            std::fs::write(root.join("config.json"), config).unwrap();
            Self { directory, pin: Sha256Digest::of(CERTIFICATE).to_string() }
        }

        /// Run against one `aapt` architecture line per APK, in file name order.
        fn stage(&self, architectures: &[&str]) -> Result<Vec<StagedApk>, StageError> {
            let signature = format!("Signer #1 certificate SHA-256 digest: {}", self.pin);
            let mut answers = vec![b"PrivateKeyEntry".to_vec(), CERTIFICATE.to_vec()];
            for line in architectures {
                let badging = format!(
                    "package: name='io.github.gglinnk.mamark' versionCode='100003101' \
                     versionName='0.2.0'\nnative-code: {line}\n"
                );
                answers.push(signature.clone().into_bytes());
                answers.push(badging.into_bytes());
            }
            let runner = ScriptedRunner::new(answers.into_iter().map(ScriptedRunner::succeeding));
            let root = self.directory.path();
            let request = StageRequest {
                apks: &root.join("apks"),
                build_tools: &root.join("build-tools"),
                config: &root.join("config.json"),
                keystore: &root.join("debug.keystore"),
                output: &root.join("output"),
            };
            verify_and_stage(&runner, &[(PIN, self.pin.as_str())], &request)
        }
    }

    #[test]
    fn staged_apks_are_listed_with_their_hashes_and_public_certificate() {
        let fixture = Fixture::new(&["a.apk", "b.apk"]);
        let staged = fixture.stage(&["'arm64-v8a'", "'x86_64'"]).unwrap();
        let output = fixture.directory.path().join("output");
        let files: Vec<_> = staged.iter().map(|apk| apk.file.as_str()).collect();
        assert_eq!(
            files,
            ["mamark-android-arm64-v8a-debug.apk", "mamark-android-x86_64-debug.apk"]
        );
        let manifest = std::fs::read_to_string(output.join(MANIFEST_FILE)).unwrap();
        let expected = format!(
            "[\n  {{\n    \"application_id\": \"io.github.gglinnk.mamark\",\n    \
             \"version_code\": 100003101,\n    \"version_name\": \"0.2.0\",\n    \
             \"abis\": [\n      \"arm64-v8a\"\n    ],\n    \"certificate_sha256\": \"{}\",\n    \
             \"file\": \"mamark-android-arm64-v8a-debug.apk\",\n    \"sha256\": \"{}\"\n  }},",
            fixture.pin,
            Sha256Digest::of(b"a.apk")
        );
        assert!(manifest.starts_with(&expected), "{manifest}");
        assert_eq!(std::fs::read(output.join(CERTIFICATE_FILE)).unwrap(), CERTIFICATE);
    }

    #[test]
    fn a_keystore_that_does_not_match_the_pin_stops_before_any_apk() {
        let mut fixture = Fixture::new(&["a.apk"]);
        // The repository pins another certificate than the one of the keystore.
        fixture.pin = "ab".repeat(32);
        let error = fixture.stage(&[]).unwrap_err();
        assert!(matches!(error, StageError::PinMismatch), "{error}");
        assert!(!fixture.directory.path().join("output").exists());
    }

    #[test]
    fn nothing_is_staged_without_both_architectures() {
        let fixture = Fixture::new(&["a.apk"]);
        let error = fixture.stage(&["'arm64-v8a'"]).unwrap_err();
        assert!(matches!(error, StageError::MissingArchitecture), "{error}");
        assert!(!fixture.directory.path().join("output").exists());
        let error = Fixture::new(&[]).stage(&[]).unwrap_err();
        assert!(matches!(error, StageError::NoApk), "{error}");
    }

    #[test]
    fn an_entry_named_like_an_apk_that_is_not_a_file_is_refused() {
        let fixture = Fixture::new(&["a.apk", "b.apk"]);
        std::fs::create_dir(fixture.directory.path().join("apks/release/c.apk")).unwrap();
        let error = fixture.stage(&["'arm64-v8a'", "'x86_64'"]).unwrap_err();
        assert!(error.to_string().ends_with("c.apk"), "{error}");
        assert!(!fixture.directory.path().join("output").exists());
    }

    #[test]
    fn two_apks_claiming_one_download_name_are_refused() {
        let fixture = Fixture::new(&["a.apk", "b.apk"]);
        let both = "'arm64-v8a' 'x86_64'";
        let error = fixture.stage(&[both, both]).unwrap_err();
        assert!(
            matches!(error, StageError::Filesystem(FilesystemError::AlreadyExists { .. })),
            "{error}"
        );
    }
}
