use std::{
    ffi::OsStr,
    io,
    path::{Component, Path},
};

use super::{FilesystemError, resolve};

/// What tells two paths of one folder apart from paths of two folders.
#[cfg(unix)]
type Identity = (u64, u64);
/// The volume and file number, which are the same through every name of the volume.
#[cfg(windows)]
type Identity = same_file::Handle;

/// Whether `path` is `directory` or lies below it, under whatever name either one is given.
///
/// Folders are told apart by identity, so a share of a folder above `directory` does not hide it.
/// A share or a bind mount rooted below `directory` does: nothing above its root is visible.
/// Neither needs to exist: names not created yet are compared by the case rules of the platform.
///
/// # Errors
///
/// An existing part of one of the paths cannot be inspected.
pub fn lies_within(path: &Path, directory: &Path) -> Result<bool, FilesystemError> {
    let directory = resolve(directory)?;
    let mut anchor = None;
    for ancestor in directory.ancestors() {
        if let Some(identity) = identity(ancestor)? {
            anchor = Some((ancestor, identity));
            break;
        }
    }
    let Some((anchor, wanted)) = anchor else {
        return Ok(false);
    };
    let missing: Vec<_> =
        directory.strip_prefix(anchor).into_iter().flat_map(Path::components).collect();
    let path = resolve(path)?;
    for ancestor in path.ancestors() {
        if identity(ancestor)?.as_ref() == Some(&wanted) {
            let mut below = path.strip_prefix(ancestor).into_iter().flat_map(Path::components);
            return Ok(missing
                .iter()
                .all(|expected| below.next().is_some_and(|found| same_name(*expected, found))));
        }
    }
    Ok(false)
}

/// The identity of what a path leads to, absent when it leads nowhere.
fn identity(path: &Path) -> Result<Option<Identity>, FilesystemError> {
    #[cfg(unix)]
    let found = std::fs::metadata(path).map(|metadata| {
        use std::os::unix::fs::MetadataExt;
        (metadata.dev(), metadata.ino())
    });
    #[cfg(windows)]
    let found = {
        use std::os::windows::fs::OpenOptionsExt;
        // No content right is asked for, so that a folder one may not list is identified too.
        std::fs::OpenOptions::new()
            .access_mode(0)
            .custom_flags(super::constants::FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .and_then(same_file::Handle::from_file)
    };
    match found {
        Ok(identity) => Ok(Some(identity)),
        Err(error)
            if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) =>
        {
            Ok(None)
        }
        Err(source) => Err(FilesystemError::Inspect { path: path.to_path_buf(), source }),
    }
}

/// Whether two names would denote one entry on the filesystems the platform uses by default.
fn same_name(left: Component<'_>, right: Component<'_>) -> bool {
    let fold = |name: &OsStr| {
        let name = name.to_string_lossy();
        if cfg!(any(windows, target_os = "macos")) {
            name.to_lowercase()
        } else {
            name.into_owned()
        }
    };
    fold(left.as_os_str()) == fold(right.as_os_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_holds_itself_and_what_is_below_it_and_nothing_beside_it() {
        let directory = tempfile::tempdir().unwrap();
        let archived = directory.path().join("target");
        std::fs::create_dir(&archived).unwrap();
        for inside in ["target", "target/a/b", "targets/../target/a"] {
            assert!(lies_within(&directory.path().join(inside), &archived).unwrap(), "{inside}");
        }
        for outside in ["", "targets", "other/target", "target/../other"] {
            assert!(!lies_within(&directory.path().join(outside), &archived).unwrap(), "{outside}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_into_a_folder_leads_inside_it() {
        let directory = tempfile::tempdir().unwrap();
        let archived = directory.path().join("target");
        std::fs::create_dir_all(archived.join("nested")).unwrap();
        let link = directory.path().join("link");
        std::os::unix::fs::symlink(archived.join("nested"), &link).unwrap();
        assert!(lies_within(&link.join("assets"), &archived).unwrap());
    }
}
