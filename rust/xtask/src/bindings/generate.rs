use std::path::{Path, PathBuf};

use super::{
    BindingsError,
    constants::{ERROR_CODES_FILE, LIMITS_FILE, PROTOCOL_FILE},
    error_codes::error_codes,
    limits::limits,
    protocol::protocol,
};
use crate::{
    filesystem::{read, try_exists, write},
    repository::application,
};

/// Write the constants of the interface, or with `check` refuse a file that differs.
///
/// Returns the files written, none with `check`.
///
/// # Errors
///
/// With `check`, a file is missing or states something else; without it, a file cannot be written.
pub fn bindings(root: &Path, check: bool) -> Result<Vec<PathBuf>, BindingsError> {
    let files = [
        (LIMITS_FILE.as_slice(), limits()),
        (ERROR_CODES_FILE.as_slice(), error_codes()),
        (PROTOCOL_FILE.as_slice(), protocol()),
    ];
    let mut written = Vec::new();
    for (parts, content) in files {
        let path = parts.iter().fold(application(root), |path, part| path.join(part));
        if !check {
            write(&path, content.as_bytes())?;
            written.push(path);
        } else if !states(&path, &content)? {
            return Err(BindingsError::Stale { path });
        }
    }
    Ok(written)
}

/// Whether a file holds the content, whatever line endings the checkout gave it.
fn states(path: &Path, content: &str) -> Result<bool, BindingsError> {
    if !try_exists(path)? {
        return Ok(false);
    }
    let found = read(path)?;
    Ok(String::from_utf8_lossy(&found).replace("\r\n", "\n") == content)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::repository::this_checkout;

    #[test]
    fn the_committed_files_state_the_rust_constants() {
        bindings(&this_checkout(), true).unwrap();
    }

    #[test]
    fn a_file_that_differs_or_is_missing_is_refused_and_written_again() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        for folder in ["lib/options", "lib/engine/error", "lib/platform/native"] {
            fs::create_dir_all(root.join("typescript/apps/mamark/src").join(folder)).unwrap();
        }
        let missing = bindings(root, true).unwrap_err();
        assert!(matches!(missing, BindingsError::Stale { .. }), "{missing}");
        let written = bindings(root, false).unwrap();
        assert_eq!(written.len(), 3);
        bindings(root, true).unwrap();
        let crlf = fs::read_to_string(&written[0]).unwrap().replace('\n', "\r\n");
        fs::write(&written[0], crlf).unwrap();
        bindings(root, true).unwrap();
        fs::write(&written[1], "export const ERROR_CODES = {} as const;\n").unwrap();
        let stale = bindings(root, true).unwrap_err();
        assert!(matches!(&stale, BindingsError::Stale { path } if *path == written[1]), "{stale}");
    }
}
