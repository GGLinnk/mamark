use std::path::{Path, PathBuf};

use super::constants::{
    APPLICATION, BUILD_OUTPUTS, LICENSE, MANIFEST, RELEASE_PROFILE, SDK_HEADER, SITE, WASM_LIBRARY,
};

/// Manifest of the Cargo workspace.
pub fn manifest(root: &Path) -> PathBuf {
    root.join(MANIFEST)
}

/// Folder of the application of the TypeScript workspace.
pub fn application(root: &Path) -> PathBuf {
    below(root, &APPLICATION)
}

/// Folder of the built web application.
pub fn site(root: &Path) -> PathBuf {
    application(root).join(SITE)
}

/// Folder of the built WASM library.
pub fn wasm_library(root: &Path) -> PathBuf {
    below(&application(root), &WASM_LIBRARY)
}

/// Build folder of a Cargo that is not configured otherwise.
pub fn build_outputs(root: &Path) -> PathBuf {
    root.join(BUILD_OUTPUTS)
}

/// Folder of the binaries and libraries built for release, in the folder Cargo builds into.
pub fn release_outputs(build_directory: &Path) -> PathBuf {
    build_directory.join(RELEASE_PROFILE)
}

/// Header of the C SDK.
pub fn sdk_header(root: &Path) -> PathBuf {
    below(root, &SDK_HEADER)
}

/// Licence of the project.
pub fn license(root: &Path) -> PathBuf {
    root.join(LICENSE)
}

/// Join part by part: a path in the verbatim form of Windows takes no forward slash.
fn below(root: &Path, parts: &[&str]) -> PathBuf {
    parts.iter().fold(root.to_path_buf(), |path, part| path.join(part))
}
