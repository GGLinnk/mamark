use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

use super::require::require;
use crate::{
    filesystem::{FilesystemError, create_new},
    release::AssetError,
};

/// Copy a file into a staging directory, keeping its permissions and modification time.
///
/// # Arguments
///
/// `name` renames the copy; the file keeps its own name without it.
///
/// # Errors
///
/// The source is not a file, the name is taken, or the copy fails.
pub fn copy_asset(source: &Path, output: &Path, name: Option<&str>) -> Result<PathBuf, AssetError> {
    require(source)?;
    let not_a_file = || AssetError::NotAFile { path: source.to_path_buf() };
    if !source.is_file() {
        return Err(not_a_file());
    }
    let destination = match name {
        Some(name) => output.join(name),
        None => output.join(source.file_name().ok_or_else(not_a_file)?),
    };
    let mut target = create_new(&destination).map_err(|error| match error {
        FilesystemError::AlreadyExists { path } => AssetError::Duplicate { path },
        other => other.into(),
    })?;
    let reading = |error| FilesystemError::Read { path: source.to_path_buf(), source: error };
    let writing = |error| FilesystemError::Write { path: destination.clone(), source: error };
    let mut origin = File::open(source).map_err(reading)?;
    let metadata = origin.metadata().map_err(reading)?;
    io::copy(&mut origin, &mut target).map_err(writing)?;
    target.set_modified(metadata.modified().map_err(reading)?).map_err(writing)?;
    target.set_permissions(metadata.permissions()).map_err(writing)?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_folder_is_not_copied_as_a_file() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("bundle.app");
        let output = directory.path().join("output");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&output).unwrap();
        let error = copy_asset(&source, &output, None).unwrap_err();
        assert!(matches!(error, AssetError::NotAFile { .. }), "{error}");
        assert!(!output.join("bundle.app").exists());
    }
}
