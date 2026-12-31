use std::fmt;

use super::{
    IdentifierError,
    constants::{HEXADECIMAL_DIGITS, TAG_DIGITS},
};

/// A full commit hash in lowercase.
#[derive(Debug, PartialEq, Eq)]
pub struct CommitSha<'text>(&'text str);

impl<'text> CommitSha<'text> {
    /// Read a commit hash written in full.
    ///
    /// # Errors
    ///
    /// The text is not 40 lowercase hexadecimal digits.
    pub fn parse(text: &'text str) -> Result<Self, IdentifierError> {
        let is_digit = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
        if text.len() == HEXADECIMAL_DIGITS && text.bytes().all(is_digit) {
            Ok(Self(text))
        } else {
            Err(IdentifierError::Commit)
        }
    }

    /// The full hash.
    pub fn as_str(&self) -> &'text str {
        self.0
    }

    /// Leading digits, as a release tag states the commit.
    pub fn tag_digits(&self) -> &'text str {
        &self.0[..TAG_DIGITS]
    }
}

impl fmt::Display for CommitSha<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}
