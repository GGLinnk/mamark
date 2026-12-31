use std::path::{Path, PathBuf};

use crate::{
    release::{
        Arch, PackageError, Platform,
        archive::{ArchiveEntry, ArchiveFormat, write_archive},
    },
    repository::{LICENSE, license, sdk_header},
};

/// Archive the command line tool, then the C SDK, each with the licence.
///
/// # Errors
///
/// A binary, a library or the header is absent, or an archive fails.
pub fn sdk(
    root: &Path,
    release: &Path,
    output: &Path,
    platform: Platform,
    arch: Arch,
) -> Result<Vec<PathBuf>, PackageError> {
    let target = platform.label(arch);
    let format = ArchiveFormat::of(platform);
    let licence = || ArchiveEntry::new(license(root), LICENSE);
    let executable = platform.executable();
    let tool = [ArchiveEntry::new(release.join(executable), executable), licence()];
    let tool = write_archive(output, &format!("mamark-cli-{target}"), &tool, format)?;
    let header = sdk_header(root);
    let libraries = platform
        .libraries()
        .into_iter()
        .map(|name| ArchiveEntry::new(release.join(&name), format!("lib/{name}")));
    let development: Vec<_> =
        libraries.chain([ArchiveEntry::new(header, "include/mamark.h"), licence()]).collect();
    let development = write_archive(output, &format!("mamark-sdk-{target}"), &development, format)?;
    Ok(vec![tool, development])
}
