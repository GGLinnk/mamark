use std::{
    error::Error,
    fs::{DirBuilder, OpenOptions},
    io::{self, Write},
    path::Path,
    thread,
    time::Instant,
};

use tempfile::TempDir;

#[cfg(unix)]
use super::constants::{PRIVATE_DIRECTORY_MODE, PRIVATE_FILE_MODE};
use super::{
    FilesystemError,
    constants::{REMOVAL_PATIENCE, REMOVAL_POLL},
    operations::open_new,
};

/// Write a new private file, creating missing parent directories as private.
///
/// On Unix, only the owner can read what is created.
/// On Windows, it inherits the rights of its parent folder.
/// The file must not exist: another identity is never replaced, and a symbolic link never followed.
///
/// # Errors
///
/// The path already exists, or the directories or the file cannot be written.
pub fn write_private(path: &Path, content: &[u8]) -> Result<(), FilesystemError> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        create_private_directories(parent)?;
    }
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, PRIVATE_FILE_MODE);
    let mut file = open_new(&mut options, path)?;
    file.write_all(content)
        .map_err(|source| FilesystemError::Write { path: path.to_path_buf(), source })
}

/// Create the missing directories of a path, on Unix readable by their owner only.
///
/// # Errors
///
/// A directory cannot be created.
fn create_private_directories(path: &Path) -> Result<(), FilesystemError> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, PRIVATE_DIRECTORY_MODE);
    builder
        .create(path)
        .map_err(|source| FilesystemError::CreateDirectory { path: path.to_path_buf(), source })
}

/// Work in a new temporary directory, removed before returning.
///
/// On Unix, only its owner can read it.
/// On Windows, it inherits the rights of the temporary folder of the system.
///
/// # Errors
///
/// The work fails, or the directory cannot be created or removed.
pub fn in_private_directory<T, E>(
    prefix: &str,
    work: impl FnOnce(&Path) -> Result<T, E>,
) -> Result<T, E>
where
    E: From<FilesystemError> + Error + Send + Sync + 'static,
{
    let directory = private_temporary_directory(prefix)?;
    let outcome = work(directory.path());
    let path = directory.path().to_path_buf();
    let Err(removal) = remove(directory) else {
        return outcome;
    };
    // A removal that fails leaves key material behind, which is reported whatever the work did.
    Err(match outcome {
        Ok(_) => FilesystemError::RemoveTemporaryDirectory { path, source: removal },
        Err(work) => FilesystemError::RemoveTemporaryDirectoryAfterFailure {
            path,
            removal,
            work: Box::new(work),
        },
    }
    .into())
}

/// Remove a temporary directory, waiting a moment for a program that still holds one of its files.
fn remove(directory: TempDir) -> io::Result<()> {
    let path = directory.keep();
    let start = Instant::now();
    loop {
        match std::fs::remove_dir_all(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                if start.elapsed() >= REMOVAL_PATIENCE {
                    return Err(error);
                }
                thread::sleep(REMOVAL_POLL);
            }
            _ => return Ok(()),
        }
    }
}

fn private_temporary_directory(prefix: &str) -> Result<TempDir, FilesystemError> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix);
    // `tempfile` gives directories the default permissions unless told otherwise.
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(PRIVATE_DIRECTORY_MODE));
    builder.tempdir().map_err(|source| FilesystemError::CreateTemporaryDirectory { source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_private_file_is_never_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("nested/debug.keystore");
        write_private(&path, b"first identity").unwrap();
        let error = write_private(&path, b"second identity").unwrap_err();
        assert!(matches!(error, FilesystemError::AlreadyExists { .. }), "{error}");
        assert_eq!(std::fs::read(&path).unwrap(), b"first identity");
    }

    /// Makes the removal of a folder fail until the returned value is used to lift the obstacle.
    #[cfg(windows)]
    fn keep(folder: &Path) -> impl FnOnce() + use<> {
        use std::os::windows::fs::OpenOptionsExt;

        // A file opened without sharing cannot be deleted.
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(folder.join("kept"))
            .unwrap();
        move || drop(file)
    }

    /// Makes the removal of a folder fail until the returned value is used to lift the obstacle.
    #[cfg(unix)]
    fn keep(folder: &Path) -> impl FnOnce() + use<> {
        use std::os::unix::fs::PermissionsExt;

        let locked = folder.join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("kept"), b"").unwrap();
        let mode = |mode| std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&locked, mode(0o500)).unwrap();
        move || std::fs::set_permissions(&locked, mode(0o700)).unwrap()
    }

    #[test]
    fn a_folder_that_stays_behind_does_not_hide_why_the_work_failed() {
        let mut kept = None;
        let outcome = in_private_directory::<(), FilesystemError>("mamark-test-", |staging| {
            kept = Some((staging.to_path_buf(), keep(staging)));
            Err(FilesystemError::UnknownHome)
        });
        let error = outcome.unwrap_err();
        let (staging, lift) = kept.unwrap();
        lift();
        std::fs::remove_dir_all(&staging).unwrap();
        let mut report = Vec::new();
        let mut next: Option<&dyn Error> = Some(&error);
        while let Some(cause) = next {
            report.push(cause.to_string());
            next = cause.source();
        }
        assert!(report[0].contains("cannot remove the temporary directory"), "{report:?}");
        let why = FilesystemError::UnknownHome.to_string();
        assert!(report.contains(&why), "{report:?}");
    }

    /// A program left behind can hold a staged file for a moment after the work is over.
    #[test]
    fn a_folder_held_for_a_moment_is_still_removed() {
        let mut left = None;
        let outcome = in_private_directory::<(), FilesystemError>("mamark-test-", |staging| {
            let lift = keep(staging);
            let holder = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(500));
                lift();
            });
            left = Some((staging.to_path_buf(), holder));
            Ok(())
        });
        let (staging, holder) = left.unwrap();
        holder.join().unwrap();
        outcome.unwrap();
        assert!(!staging.exists());
    }

    #[cfg(unix)]
    #[test]
    fn private_paths_are_owner_only_and_a_symbolic_link_is_not_followed() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("nested/debug.keystore");
        write_private(&path, b"key").unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), PRIVATE_FILE_MODE);
        assert_eq!(mode(path.parent().unwrap()), PRIVATE_DIRECTORY_MODE);
        in_private_directory::<_, FilesystemError>("mamark-test-", |staging| {
            assert_eq!(mode(staging), PRIVATE_DIRECTORY_MODE);
            Ok(())
        })
        .unwrap();

        let target = directory.path().join("target");
        let link = directory.path().join("link");
        symlink(&target, &link).unwrap();
        assert!(write_private(&link, b"key").is_err());
        assert!(!target.exists());
    }
}
