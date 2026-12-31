use std::path::Path;

use walkdir::{DirEntry, WalkDir};

use super::FilesystemError;

/// Every entry below a directory, depth first in name order, the directory itself excluded.
///
/// Symbolic links are listed and never descended into.
/// A missing directory holds no entry.
///
/// # Errors
///
/// A directory cannot be listed.
pub fn walk(root: &Path) -> Result<Vec<DirEntry>, FilesystemError> {
    if !super::try_exists(root)? {
        return Ok(Vec::new());
    }
    WalkDir::new(root)
        .min_depth(1)
        .sort_by_file_name()
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|source| FilesystemError::Walk { path: root.to_path_buf(), source })
}
