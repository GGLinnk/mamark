use super::constants::PNG_EXTENSION;
use super::{WriteError, is_standard_stream};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

/// Write the PNG to a new file or to standard output.
pub fn write_png(path: &Path, bytes: &[u8]) -> Result<(), WriteError> {
    if is_standard_stream(path) {
        let mut output = io::stdout().lock();
        output.write_all(bytes).map_err(WriteError::StandardOutput)?;
        return output.flush().map_err(WriteError::FlushStandardOutput);
    }
    let is_png = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(PNG_EXTENSION));
    if !is_png {
        return Err(WriteError::NotPngExtension);
    }
    let mut output = OpenOptions::new().write(true).create_new(true).open(path).map_err(
        |source| match source.kind() {
            io::ErrorKind::AlreadyExists => WriteError::AlreadyExists,
            _ => WriteError::Create(source),
        },
    )?;
    // The file is not removed by name on error: another process could have replaced it.
    output.write_all(bytes).and_then(|()| output.sync_all()).map_err(WriteError::Incomplete)
}
