use super::{InputRole, ReadError, is_standard_stream};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Read a file, or standard input, of at most `maximum` bytes.
pub fn read(path: &Path, role: InputRole, maximum: usize) -> Result<Vec<u8>, ReadError> {
    if is_standard_stream(path) {
        return read_bounded(io::stdin().lock(), role, maximum);
    }
    let file = File::open(path).map_err(|source| ReadError::Open { role, source })?;
    let length = file.metadata().map_err(|source| ReadError::Read { role, source })?.len();
    if length > maximum as u64 {
        return Err(ReadError::TooLarge { role, maximum });
    }
    read_bounded(file, role, maximum)
}

/// Read a stream whose length is unknown, stopping one byte past the bound.
fn read_bounded(reader: impl Read, role: InputRole, maximum: usize) -> Result<Vec<u8>, ReadError> {
    let mut bytes = Vec::new();
    reader
        .take((maximum as u64).saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|source| ReadError::Read { role, source })?;
    if bytes.len() > maximum {
        return Err(ReadError::TooLarge { role, maximum });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn sequential_reads_are_bounded() {
        let bounded = |bytes: &'static [u8], maximum| {
            read_bounded(Cursor::new(bytes), InputRole::Image, maximum)
        };
        assert_eq!(bounded(b"abc", 3).unwrap(), b"abc");
        assert!(matches!(bounded(b"abcd", 3), Err(ReadError::TooLarge { maximum: 3, .. })));
        assert_eq!(bounded(b"", 0).unwrap(), b"");
        assert_eq!(bounded(b"abc", usize::MAX).unwrap(), b"abc");
    }
}
