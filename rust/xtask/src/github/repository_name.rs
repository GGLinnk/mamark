use std::fmt;

use super::{IdentifierError, constants::REPOSITORY_NAME};

/// A repository written `owner/name`.
#[derive(Debug, PartialEq, Eq)]
pub struct RepositoryName<'text>(&'text str);

impl<'text> RepositoryName<'text> {
    /// Read a repository written `owner/name`.
    ///
    /// # Errors
    ///
    /// The text is not `owner/name`.
    pub fn parse(text: &'text str) -> Result<Self, IdentifierError> {
        if REPOSITORY_NAME.is_match(text) {
            Ok(Self(text))
        } else {
            Err(IdentifierError::Repository)
        }
    }

    /// The `owner/name` text.
    pub fn as_str(&self) -> &'text str {
        self.0
    }
}

impl fmt::Display for RepositoryName<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_owner_and_name_are_accepted() {
        assert!(RepositoryName::parse("GGLinnk/mamark").is_ok());
        for value in ["mamark", "a/b/c", "a/b\n", "a b/c", "a/", "a/b?x=1"] {
            assert!(RepositoryName::parse(value).is_err(), "{value:?}");
        }
    }
}
