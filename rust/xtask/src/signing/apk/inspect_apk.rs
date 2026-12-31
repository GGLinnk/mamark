use std::path::Path;

use super::{
    ApkError, ApkReport,
    abi::Abi,
    constants::{APPLICATION_ID, NATIVE_CODE_LINE, PACKAGE_LINE, QUOTED_WORD},
    signer_digest::signer_digest,
};
use crate::{
    digest::Sha256Digest,
    filesystem::file_name,
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
};

/// Check the signature, identity, version code and architectures of one APK.
///
/// Missing on Windows: the SDK ships `apksigner` there as a batch file, which is not launched.
///
/// # Errors
///
/// An SDK tool fails or reports something other than the expected APK.
pub fn inspect_apk(
    runner: &dyn CommandRunner,
    apk: &Path,
    build_tools: &Path,
    pin: Sha256Digest,
    version_code: u64,
) -> Result<ApkReport, ApkError> {
    let name = file_name(apk);
    let run = |tool: &str, arguments: &[&str]| -> Result<String, ApkError> {
        let call = Invocation::new(build_tools.join(tool)).arguments(arguments).argument(apk);
        let output = checked_output(runner, &call, FailureOutput::Withheld)?;
        String::from_utf8(output)
            .map_err(|source| ApkError::Encoding { tool: call.tool(), source: source.utf8_error() })
    };
    let signature = run("apksigner", &["verify", "--verbose", "--print-certs"])?;
    let signer = signer_digest(&signature)
        .map_err(|source| ApkError::Signer { apk: name.clone(), source })?;
    if signer != pin {
        return Err(ApkError::UnexpectedCertificate { apk: name });
    }
    let badging = run("aapt", &["dump", "badging"])?;
    let Some(package) = PACKAGE_LINE.captures(&badging) else {
        return Err(ApkError::NoPackage { apk: name });
    };
    if &package["identifier"] != APPLICATION_ID {
        return Err(ApkError::ApplicationId { apk: name, found: package["identifier"].to_owned() });
    }
    let found: u64 = package["code"]
        .parse()
        .map_err(|source| ApkError::UnreadableVersionCode { apk: name.clone(), source })?;
    if found != version_code {
        return Err(ApkError::VersionCode { apk: name, found, expected: version_code });
    }
    Ok(ApkReport {
        application_id: APPLICATION_ID,
        version_code,
        version_name: package["version"].to_owned(),
        abis: architectures(&badging, &name)?,
        certificate_sha256: pin,
    })
}

/// Sorted architectures of the `native-code` line, all of them supported.
fn architectures(badging: &str, apk: &str) -> Result<Vec<Abi>, ApkError> {
    let listed =
        NATIVE_CODE_LINE.captures(badging).map(|line| line[1].to_owned()).unwrap_or_default();
    let mut abis = QUOTED_WORD
        .captures_iter(&listed)
        .map(|quoted| {
            Abi::from_name(&quoted[1]).ok_or_else(|| ApkError::UnsupportedArchitecture {
                apk: apk.to_owned(),
                architecture: quoted[1].to_owned(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if abis.is_empty() {
        return Err(ApkError::NoArchitecture { apk: apk.to_owned() });
    }
    abis.sort();
    Ok(abis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::ScriptedRunner;

    const BADGING: &str = "package: name='io.github.gglinnk.mamark' versionCode='100003101' \
                           versionName='0.2.0'\nnative-code: 'arm64-v8a' 'x86_64'\n";
    const VERSION_CODE: u64 = 100_003_101;

    #[test]
    fn the_pinned_identifier_is_the_one_of_the_application() {
        let configuration = include_str!("../../../../apps/mamark-app/tauri.conf.json");
        let configuration: serde_json::Value = serde_json::from_str(configuration).unwrap();
        assert_eq!(configuration["identifier"], APPLICATION_ID);
    }

    fn signature(byte: &str) -> String {
        format!("Signer #1 certificate SHA-256 digest: {}", byte.repeat(32))
    }

    fn inspect(signature: &str, badging: &str) -> Result<ApkReport, ApkError> {
        let answers = [signature, badging].map(ScriptedRunner::succeeding);
        let pin = Sha256Digest::parse_fingerprint(&"ab".repeat(32)).unwrap();
        let runner = ScriptedRunner::new(answers);
        inspect_apk(&runner, Path::new("preview.apk"), Path::new("/sdk"), pin, VERSION_CODE)
    }

    #[test]
    fn apk_verification_checks_identity_version_and_pin() {
        let report = inspect(&signature("ab"), BADGING).unwrap();
        assert_eq!(report.abis, [Abi::Arm64, Abi::X8664]);
        assert_eq!(report.version_name, "0.2.0");
        for (from, to) in [
            ("100003101", "2000"),
            ("io.github.gglinnk.mamark", "other.app"),
            ("arm64-v8a", "unknown-abi"),
        ] {
            assert!(inspect(&signature("ab"), &BADGING.replace(from, to)).is_err(), "{to}");
        }
        let error = inspect(&signature("cd"), BADGING).unwrap_err();
        assert!(matches!(error, ApkError::UnexpectedCertificate { .. }), "{error}");
    }

    #[test]
    fn an_apk_without_native_code_is_refused() {
        let badging = BADGING.lines().next().unwrap();
        let error = inspect(&signature("ab"), badging).unwrap_err();
        assert!(matches!(error, ApkError::NoArchitecture { .. }), "{error}");
    }
}
