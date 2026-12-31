use std::path::{Path, PathBuf};

use super::{ArchiveEntry, ArchiveFormat, tarball::write_tarball, zip_bundle::write_zip};
use crate::{
    filesystem::{FilesystemError, create_new},
    release::{ArchiveError, asset::require},
};

/// Create the archive `name` in a directory from files and directory trees.
///
/// # Errors
///
/// A source is absent, the archive exists, or it cannot be written.
pub fn write_archive(
    output: &Path,
    name: &str,
    entries: &[ArchiveEntry],
    format: ArchiveFormat,
) -> Result<PathBuf, ArchiveError> {
    for entry in entries {
        require(&entry.source)?;
    }
    let destination = output.join(format!("{name}.{}", format.extension()));
    let file = create_new(&destination).map_err(|error| match error {
        FilesystemError::AlreadyExists { path } => ArchiveError::AlreadyExists { path },
        other => other.into(),
    })?;
    match format {
        ArchiveFormat::Zip => write_zip(file, entries)?,
        ArchiveFormat::TarGz => write_tarball(file, entries)?,
    }
    Ok(destination)
}
