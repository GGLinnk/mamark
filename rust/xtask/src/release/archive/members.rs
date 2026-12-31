use std::path::{Path, PathBuf};

use super::ArchiveEntry;
use crate::{filesystem::walk, release::ArchiveError};

/// A source path and the name it takes inside an archive.
pub type Member = (PathBuf, PathBuf);

/// An entry followed, when it is a directory, by everything below it in name order.
pub fn members(entry: &ArchiveEntry, is_directory: bool) -> Result<Vec<Member>, ArchiveError> {
    let name = Path::new(&entry.label);
    let mut members = vec![(entry.source.clone(), name.to_path_buf())];
    if is_directory {
        members.extend(walk(&entry.source)?.into_iter().map(|child| {
            let relative = child.path().strip_prefix(&entry.source).unwrap_or(child.path());
            let inside = name.join(relative);
            (child.into_path(), inside)
        }));
    }
    Ok(members)
}
