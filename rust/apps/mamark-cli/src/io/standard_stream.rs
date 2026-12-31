use super::constants::STANDARD_STREAM;
use std::path::Path;

/// Whether the file name stands for standard input or output.
pub fn is_standard_stream(path: &Path) -> bool {
    path == Path::new(STANDARD_STREAM)
}
