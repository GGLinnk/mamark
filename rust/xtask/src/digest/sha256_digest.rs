use std::{fmt, fs::File, io, path::Path};

use serde::{Serialize, Serializer};
use sha2::{Digest, Sha256};

use super::{
    FingerprintError,
    constants::{DIGEST_BYTES, HEXADECIMAL_DIGITS},
};
use crate::filesystem::FilesystemError;

/// A SHA-256 value, written as 64 lowercase hexadecimal digits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Sha256Digest([u8; DIGEST_BYTES]);

impl Sha256Digest {
    /// Digest of bytes held in memory.
    pub fn of(content: &[u8]) -> Self {
        Self(Sha256::digest(content).into())
    }

    /// Digest of a file, read in pieces.
    ///
    /// # Errors
    ///
    /// The file cannot be read.
    pub fn of_file(path: &Path) -> Result<Self, FilesystemError> {
        let failure = |source| FilesystemError::Read { path: path.to_path_buf(), source };
        let mut file = File::open(path).map_err(failure)?;
        let mut hasher = Sha256::new();
        io::copy(&mut file, &mut hasher).map_err(failure)?;
        Ok(Self(hasher.finalize().into()))
    }

    /// Parse a certificate fingerprint, colons and surrounding blanks allowed.
    ///
    /// # Errors
    ///
    /// The text is not the hexadecimal form of 32 bytes.
    pub fn parse_fingerprint(text: &str) -> Result<Self, FingerprintError> {
        let digits = text.trim().replace(':', "");
        let mut bytes = [0; DIGEST_BYTES];
        hex::decode_to_slice(&digits, &mut bytes).map_err(|source| match source {
            hex::FromHexError::InvalidHexCharacter { .. } => {
                FingerprintError::NotHexadecimal(source)
            }
            hex::FromHexError::OddLength | hex::FromHexError::InvalidStringLength => {
                let expected = HEXADECIMAL_DIGITS;
                FingerprintError::Length { expected, found: digits.chars().count(), source }
            }
        })?;
        Ok(Self(bytes))
    }
}

impl fmt::Display for Sha256Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for Sha256Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl Serialize for Sha256Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_requires_complete_digest() {
        let parsed = Sha256Digest::parse_fingerprint(&["AB"; 32].join(":")).unwrap();
        assert_eq!(parsed.to_string(), "ab".repeat(32));
        for value in [String::new(), "ab".repeat(31), "a".repeat(63), "ab".repeat(33)] {
            let error = Sha256Digest::parse_fingerprint(&value).unwrap_err();
            let found = value.len();
            assert!(
                matches!(error, FingerprintError::Length { expected: 64, found: got, .. } if got == found),
                "{value}: {error}"
            );
        }
        let error = Sha256Digest::parse_fingerprint(&"x".repeat(64)).unwrap_err();
        assert!(matches!(error, FingerprintError::NotHexadecimal(_)), "{error}");
    }

    #[test]
    fn digest_of_a_file_matches_the_published_vector() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("abc");
        std::fs::write(&path, b"abc").unwrap();
        // FIPS 180-2 example for the message "abc".
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(Sha256Digest::of_file(&path).unwrap().to_string(), expected);
        assert_eq!(Sha256Digest::of(b"abc").to_string(), expected);
    }
}
