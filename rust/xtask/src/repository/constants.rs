/// Variable in which Cargo names itself to the programs it runs.
pub const CARGO_VARIABLE: &str = "CARGO";
/// Cargo, when the tool was not started through it.
pub const CARGO: &str = "cargo";
/// Manifest of the Cargo workspace, at the root of a checkout.
pub const MANIFEST: &str = "Cargo.toml";

/// Marks the root of a checkout whose crates are under `rust/`, wherever its manifest is.
pub const CRATES_IN_RUST_MARK: [&str; 4] = ["rust", "crates", "mamark-core", "Cargo.toml"];
/// Marks the root of a checkout whose crates are at that root.
pub const CRATES_AT_ROOT_MARK: [&str; 3] = ["crates", "mamark-core", "Cargo.toml"];

/// Folder of the application of the TypeScript workspace, below the root of a checkout.
pub const APPLICATION: [&str; 3] = ["typescript", "apps", "mamark"];
/// Folder of the built web application, below the application.
pub const SITE: &str = "dist";
/// Folder of the built WASM library, below the application.
pub const WASM_LIBRARY: [&str; 4] = ["src", "lib", "wasm", "pkg"];
/// Build folder of a Cargo that is not configured otherwise, at the root.
pub const BUILD_OUTPUTS: &str = "target";
/// Folder of the release profile, below the build folder.
pub const RELEASE_PROFILE: &str = "release";
/// Folders of the profiles an application is built with.
pub const PROFILES: [&str; 2] = ["debug", RELEASE_PROFILE];
/// Header of the C SDK, below the root.
pub const SDK_HEADER: [&str; 5] = ["rust", "crates", "mamark-ffi", "include", "mamark.h"];
/// Licence every download carries, at the root of a checkout and inside each archive.
pub const LICENSE: &str = "LICENSE";
/// File `wasm-pack` writes to keep its package out of version control.
pub const WASM_IGNORE_FILE: &str = ".gitignore";
/// Name of the C SDK library, without the prefix and suffix of a platform.
pub const SDK_LIBRARY: &str = "mamark_ffi";
