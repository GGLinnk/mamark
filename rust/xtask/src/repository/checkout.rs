use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::constants::{CRATES_AT_ROOT_MARK, CRATES_IN_RUST_MARK};
use crate::filesystem::{FilesystemError, resolve};

/// The mamark checkout a path lies in, whether or not the path exists yet.
///
/// A checkout is recognised by the manifest of its engine crate, wherever the tool was built.
/// Its crates are under `rust/crates/` or `crates/`: both places count.
/// The manifest is looked for above where the path really leads; see also: `filesystem::resolve`.
///
/// # Errors
///
/// An ancestor of the path cannot be inspected.
pub fn containing_checkout(path: &Path) -> Result<Option<PathBuf>, FilesystemError> {
    let resolved = resolve(path)?;
    // The mark of crates under `rust/` goes first: the other one also matches `rust/` itself.
    for parts in [&CRATES_IN_RUST_MARK[..], &CRATES_AT_ROOT_MARK[..]] {
        for ancestor in resolved.ancestors() {
            // Joined part by part: the verbatim form of a Windows path takes no forward slash.
            let mark = parts.iter().fold(ancestor.to_path_buf(), |path, part| path.join(part));
            match fs::metadata(&mark) {
                Ok(_) => return Ok(Some(ancestor.to_path_buf())),
                // An ancestor that does not exist, or that is a file, holds no mark.
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                    ) => {}
                Err(source) => return Err(FilesystemError::Inspect { path: mark, source }),
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::{super::test_checkout::this_checkout, *};

    #[test]
    fn this_repository_is_recognised_from_any_of_its_folders() {
        let checkout = resolve(&this_checkout()).unwrap();
        let inside =
            ["", "rust", "rust/xtask/src/main.rs", "typescript", "docs", "not/created/yet"];
        for inside in inside {
            let found = containing_checkout(&this_checkout().join(inside)).unwrap();
            assert_eq!(found.as_deref(), Some(checkout.as_path()), "{inside}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_inspected_is_not_taken_for_outside() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        // The folder that would hold the mark of a checkout cannot be searched.
        let locked = directory.path().join(CRATES_IN_RUST_MARK[0]);
        fs::create_dir(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let found = containing_checkout(&directory.path().join("debug.keystore"));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(found.is_err(), "{found:?}");
    }

    #[test]
    fn a_folder_outside_any_checkout_is_not_one() {
        let directory = tempfile::tempdir().unwrap();
        // A git repository without the project files is not protected.
        fs::create_dir(directory.path().join(".git")).unwrap();
        let keystore = directory.path().join("keys/debug.keystore");
        assert_eq!(containing_checkout(&keystore).unwrap(), None);
    }
}
