use std::path::Path;

use crate::{filesystem::try_exists, release::AssetError};

/// Check that a build output to distribute is there.
///
/// # Errors
///
/// The distribution file is absent.
pub fn require(path: &Path) -> Result<(), AssetError> {
    if try_exists(path)? { Ok(()) } else { Err(AssetError::Missing { path: path.to_path_buf() }) }
}
