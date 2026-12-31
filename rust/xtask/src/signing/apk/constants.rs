use std::sync::LazyLock;

use regex::Regex;

/// Identifier every published APK carries, so that it updates the installed application.
///
/// Pinned apart from the Tauri configuration: a changed identifier there does not reach a release.
pub const APPLICATION_ID: &str = "io.github.gglinnk.mamark";

/// Published list of the APKs with their signature and versions.
pub const MANIFEST_FILE: &str = "android-signing.json";

/// Published public certificate of the signing key.
pub const CERTIFICATE_FILE: &str = "android-debug-certificate.der";

/// The line `apksigner` prints for each signer.
pub static SIGNER_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^Signer #\d+ certificate SHA-256 digest:\s*([0-9A-Fa-f:]+)\s*$")
        .expect("the pattern is a valid literal")
});

/// The `aapt dump badging` line naming the package, its version code and version name.
pub static PACKAGE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^package: name='(?P<identifier>[^']+)' versionCode='(?P<code>\d+)' versionName='(?P<version>[^']*)'")
        .expect("the pattern is a valid literal")
});

/// The `aapt dump badging` line listing the native architectures.
pub static NATIVE_CODE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^native-code:\s*(.+)$").expect("the pattern is a valid literal")
});

/// One name of the list `aapt` writes on the `native-code` line.
pub static QUOTED_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("'([^']+)'").expect("the pattern is a valid literal"));
