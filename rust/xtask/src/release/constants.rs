use std::sync::LazyLock;

use regex::Regex;

/// Files only the web build of the frontend writes, and the application cannot do without.
pub const WEB_BUILD_FILES: [&str; 2] = ["sw.js", "manifest.webmanifest"];

/// Extension of the WebAssembly module the web build embeds, the engine of the application.
pub const ENGINE_MODULE_EXTENSION: &str = "wasm";

/// Folder of the iOS build outputs, below the root of a checkout.
pub const SIMULATOR_BUILD: [&str; 6] = ["rust", "apps", "mamark-app", "gen", "apple", "build"];

/// Prefix of the Actions artifacts that carry distribution files.
pub const ARTIFACT_PREFIX: &str = "mamark-release-";

/// Variable in which Tauri tells its hooks the target of the build.
pub const TARGET_TRIPLE_VARIABLE: &str = "TAURI_ENV_TARGET_TRIPLE";

/// Extensions, in lowercase, of files that carry private keys.
pub const PRIVATE_KEY_EXTENSIONS: [&str; 5] = ["keystore", "jks", "p12", "pfx", "key"];

/// File of a release that lists its distributions and their hashes.
pub const MANIFEST_FILE: &str = "release.json";
/// File of a release that checksum tools verify the others with.
pub const CHECKSUMS_FILE: &str = "SHA256SUMS";
/// File holding the notes of a release, written beside its staging directory.
pub const NOTES_FILE: &str = "release-notes.md";

/// Name of the one workflow whose runs provide release files.
pub const VALIDATION_WORKFLOW: &str = "Validate and package";
/// File of that workflow, below the root of a checkout.
pub const VALIDATION_WORKFLOW_PATH: &str = ".github/workflows/ci.yml";
/// Branch a run must build to provide release files.
pub const RELEASE_BRANCH: &str = "main";
/// Event of a run that someone started by hand, the only one that provides release files.
pub const DISPATCH_EVENT: &str = "workflow_dispatch";

/// Bits of a file mode that the mode field of a tar entry holds.
pub const PERMISSION_BITS: u32 = 0o7777;

/// Largest page the Actions API serves.
pub const PAGE_SIZE: u32 = 100;

/// State the Actions API gives a run or a job that has ended.
pub const COMPLETED: &str = "completed";
/// Conclusion the Actions API gives a run or a job that succeeded.
pub const SUCCESS: &str = "success";
/// Conclusion the Actions API gives a job that was not selected.
pub const SKIPPED: &str = "skipped";

/// Job that builds the frontend the native builds embed.
const NATIVE_ASSETS: &str = "native-assets";
/// Job that tests the built Android application on an emulator.
const ANDROID_ACCEPTANCE: &str = "android-acceptance";

/// Every job the publication job of the validation workflow depends on.
pub const BUILD_JOBS: [&str; 8] =
    ["source", "rust", "web", "desktop", "android", "ios", ANDROID_ACCEPTANCE, NATIVE_ASSETS];
/// The build jobs that produce nothing to download.
pub const SUPPORT_JOBS: [&str; 2] = [NATIVE_ASSETS, ANDROID_ACCEPTANCE];
/// Names the jobs that only publish a run can carry.
pub const PUBLISHER_JOBS: [&str; 4] = [
    "Release / Build the release tool",
    "Release / Publish existing distributions",
    "Publish existing distributions",
    "Publish downloadable prerelease",
];

/// File name a release asset may carry.
pub static ASSET_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A[A-Za-z0-9][A-Za-z0-9._+-]*\z").expect("the pattern is a valid literal")
});
/// Numeric ID of a workflow run.
pub static RUN_ID_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[1-9][0-9]*\z").expect("the pattern is a valid literal"));
/// Name of a distribution artifact, safe as a directory name.
pub static DISTRIBUTION_NAME: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = format!(r"\A{ARTIFACT_PREFIX}[A-Za-z0-9._-]+\z");
    Regex::new(&pattern).expect("the prefix holds no pattern syntax")
});
