use std::path::{Path, PathBuf};

use crate::{
    filesystem::{file_name, walk},
    release::{
        Arch, PackageError,
        archive::{ArchiveEntry, ArchiveFormat, write_archive},
        constants::SIMULATOR_BUILD,
    },
};

/// Archive the only simulator application the iOS build produced.
///
/// # Errors
///
/// There is not exactly one application, or the archive fails.
pub fn ios(root: &Path, output: &Path, arch: Arch) -> Result<Vec<PathBuf>, PackageError> {
    let build = SIMULATOR_BUILD.iter().fold(root.to_path_buf(), |path, part| path.join(part));
    let is_bundle = |path: &Path| path.extension().is_some_and(|extension| extension == "app");
    let applications: Vec<PathBuf> = walk(&build)?
        .into_iter()
        .map(walkdir::DirEntry::into_path)
        .filter(|path| is_bundle(path))
        .filter(|path| {
            // A bundle nested inside another one belongs to it.
            let within_build = path.strip_prefix(&build).unwrap_or(path);
            !within_build.ancestors().skip(1).any(is_bundle)
        })
        .collect();
    let [application_bundle] = applications.as_slice() else {
        return Err(PackageError::IosApplicationCount { found: applications.len() });
    };
    let entries = [ArchiveEntry::new(application_bundle, file_name(application_bundle))];
    let name = format!("mamark-ios-simulator-{}", arch.slug());
    Ok(vec![write_archive(output, &name, &entries, ArchiveFormat::TarGz)?])
}
