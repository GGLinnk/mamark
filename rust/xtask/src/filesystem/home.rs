use std::path::{Component, Path, PathBuf};

use super::FilesystemError;

/// Replace a leading `~` component by the home directory.
///
/// # Errors
///
/// The path starts with `~user`, or the home directory is unknown.
pub fn expand_home(path: &Path, home: Option<&Path>) -> Result<PathBuf, FilesystemError> {
    let mut components = path.components();
    let Some(Component::Normal(first)) = components.next() else {
        return Ok(path.to_path_buf());
    };
    if first == "~" {
        let home = home.ok_or(FilesystemError::UnknownHome)?;
        return Ok(home.join(components.as_path()));
    }
    if first.to_string_lossy().starts_with('~') {
        // Taken literally, such a path would write into a directory named after the user.
        return Err(FilesystemError::OtherUserHome { path: path.to_path_buf() });
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_leading_tilde_component_expands() {
        let home = Path::new("/home/owner");
        let expand = |path: &str| expand_home(Path::new(path), Some(home)).unwrap();
        assert_eq!(expand("~/keys/debug.keystore"), home.join("keys/debug.keystore"));
        assert_eq!(expand("keys/~/debug.keystore"), PathBuf::from("keys/~/debug.keystore"));
        assert!(expand_home(Path::new("~other/key"), Some(home)).is_err());
        assert!(expand_home(Path::new("~/key"), None).is_err());
    }
}
