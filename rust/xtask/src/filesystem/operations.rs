use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Component, Path, PathBuf},
};

use super::{FilesystemError, constants::MAXIMUM_LINK_HOPS};

/// Whole content of a file.
///
/// # Errors
///
/// The file cannot be read.
pub fn read(path: &Path) -> Result<Vec<u8>, FilesystemError> {
    fs::read(path).map_err(|source| FilesystemError::Read { path: path.to_path_buf(), source })
}

/// Create or replace a file.
///
/// # Errors
///
/// The file cannot be written.
pub fn write(path: &Path, content: impl AsRef<[u8]>) -> Result<(), FilesystemError> {
    fs::write(path, content)
        .map_err(|source| FilesystemError::Write { path: path.to_path_buf(), source })
}

/// Create a file that does not exist yet, never following a symbolic link.
///
/// # Errors
///
/// The path already exists or the file cannot be created.
pub fn create_new(path: &Path) -> Result<File, FilesystemError> {
    open_new(&mut OpenOptions::new(), path)
}

/// Open for writing a file the options must create, with whatever else they set.
///
/// # Errors
///
/// The path already exists or the file cannot be created.
pub fn open_new(options: &mut OpenOptions, path: &Path) -> Result<File, FilesystemError> {
    options.write(true).create_new(true).open(path).map_err(|source| match source.kind() {
        io::ErrorKind::AlreadyExists => FilesystemError::AlreadyExists { path: path.to_path_buf() },
        _ => FilesystemError::Create { path: path.to_path_buf(), source },
    })
}

/// Last part of a path as text, or the whole path when it has none.
pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

/// Remove a file.
///
/// # Errors
///
/// The file cannot be removed.
pub fn remove_file(path: &Path) -> Result<(), FilesystemError> {
    fs::remove_file(path)
        .map_err(|source| FilesystemError::Remove { path: path.to_path_buf(), source })
}

/// Create the missing directories of a path.
///
/// # Errors
///
/// A directory of the path cannot be created.
pub fn create_directories(path: &Path) -> Result<(), FilesystemError> {
    fs::create_dir_all(path)
        .map_err(|source| FilesystemError::CreateDirectory { path: path.to_path_buf(), source })
}

/// Whether the path, symbolic links followed, leads to something.
///
/// # Errors
///
/// The answer cannot be determined.
pub fn try_exists(path: &Path) -> Result<bool, FilesystemError> {
    path.try_exists()
        .map_err(|source| FilesystemError::Inspect { path: path.to_path_buf(), source })
}

/// Where a path really leads, whether or not it exists.
///
/// What exists is named as the system names it, followed by the names not created yet.
/// Links, dangling ones included, junctions and short names are resolved.
/// Substituted and mapped drives are resolved too.
/// Existing names take the case of the disk, and Windows drops trailing dots.
///
/// A share or a bind mount rooted in a subfolder hides what is above its root.
///
/// # Errors
///
/// An existing part of the path cannot be resolved, or its links never end.
pub fn resolve(path: &Path) -> Result<PathBuf, FilesystemError> {
    let failure = |source| FilesystemError::Resolve { path: path.to_path_buf(), source };
    let absolute = std::path::absolute(path).map_err(failure)?;
    // A link is followed from the real place of its folder, and its target may go by another name.
    let mut named = system_name(&absolute).map_err(failure)?;
    for _ in 0..=MAXIMUM_LINK_HOPS {
        let Some(target) = past_dangling_link(&named).map_err(failure)? else {
            let followed = soft_canonicalize::soft_canonicalize(named).map_err(failure)?;
            let real = system_name(&followed).map_err(failure)?;
            return Ok(dunce::simplified(&real).to_path_buf());
        };
        named = system_name(&target).map_err(failure)?;
    }
    Err(FilesystemError::LinkChain { path: path.to_path_buf() })
}

/// The path with its first dangling link replaced by its target, absent without such a link.
///
/// The folder of that link is the deepest existing one, which `system_name` has named already.
fn past_dangling_link(path: &Path) -> io::Result<Option<PathBuf>> {
    let mut reached = PathBuf::new();
    let mut components = path.components();
    while let Some(component) = components.next() {
        let folder = reached.clone();
        reached.push(component);
        // A drive or a root on its own is not a name that can be a link.
        if !matches!(component, Component::Normal(_)) || reached.try_exists()? {
            continue;
        }
        if !fs::symlink_metadata(&reached).is_ok_and(|metadata| metadata.is_symlink()) {
            return Ok(None);
        }
        // A relative target is followed from the folder of its link.
        let mut target = dunce::simplified(&folder).join(fs::read_link(&reached)?);
        // Joining nothing would leave a trailing separator.
        let rest = components.as_path();
        if !rest.as_os_str().is_empty() {
            target.push(rest);
        }
        return Ok(Some(std::path::absolute(target)?));
    }
    Ok(None)
}

/// The path with its deepest existing part under the name the system itself gives it.
fn system_name(path: &Path) -> io::Result<PathBuf> {
    for ancestor in path.ancestors() {
        match fs::canonicalize(ancestor) {
            Ok(real) => {
                return Ok(match path.strip_prefix(ancestor) {
                    // Joining nothing would leave a trailing separator.
                    Ok(missing) if !missing.as_os_str().is_empty() => real.join(missing),
                    _ => real,
                });
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(path.to_path_buf())
}

/// Paths of the entries of a directory, in name order.
///
/// # Errors
///
/// The directory cannot be listed.
pub fn read_directory(path: &Path) -> Result<Vec<PathBuf>, FilesystemError> {
    let failure = |source| FilesystemError::ReadDirectory { path: path.to_path_buf(), source };
    let mut entries = fs::read_dir(path)
        .map_err(failure)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(failure))
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filesystem::link_file;

    #[test]
    fn a_chain_of_dangling_links_is_followed_to_its_end() {
        let directory = tempfile::tempdir().unwrap();
        let folder = resolve(directory.path()).unwrap();
        link_file(Path::new("second"), &folder.join("first"));
        link_file(Path::new("missing"), &folder.join("second"));
        assert_eq!(resolve(&folder.join("first")).unwrap(), folder.join("missing"));
    }

    #[test]
    fn links_that_lead_to_each_other_are_refused() {
        let directory = tempfile::tempdir().unwrap();
        link_file(Path::new("second"), &directory.path().join("first"));
        link_file(Path::new("first"), &directory.path().join("second"));
        let error = resolve(&directory.path().join("first")).unwrap_err();
        assert!(matches!(error, FilesystemError::Resolve { .. }), "{error}");
    }

    /// Links `0`, `1` and so on in a folder, each naming the next, the last naming nothing.
    fn dangling_chain(folder: &Path, links: usize) -> PathBuf {
        for hop in 0..links {
            link_file(Path::new(&(hop + 1).to_string()), &folder.join(hop.to_string()));
        }
        folder.join("0")
    }

    /// Windows follows more links than the bound, so the bound is what stops the chain.
    #[cfg(windows)]
    #[test]
    fn a_chain_of_links_longer_than_the_bound_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let folder = resolve(directory.path()).unwrap();
        let first = dangling_chain(&folder, MAXIMUM_LINK_HOPS);
        assert_eq!(resolve(&first).unwrap(), folder.join(MAXIMUM_LINK_HOPS.to_string()));
        let longer = tempfile::tempdir().unwrap();
        let first = dangling_chain(&resolve(longer.path()).unwrap(), MAXIMUM_LINK_HOPS + 1);
        let error = resolve(&first).unwrap_err();
        assert!(matches!(error, FilesystemError::LinkChain { .. }), "{error}");
    }

    /// A Unix system gives up on the chain itself, before the bound is reached.
    #[cfg(unix)]
    #[test]
    fn a_chain_of_links_longer_than_the_bound_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let folder = resolve(directory.path()).unwrap();
        let first = dangling_chain(&folder, MAXIMUM_LINK_HOPS + 1);
        let error = resolve(&first).unwrap_err();
        assert!(matches!(error, FilesystemError::Resolve { .. }), "{error}");
    }
}
