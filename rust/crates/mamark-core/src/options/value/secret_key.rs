use crate::OptionsError;
use crate::options::constants::SECRET_KEY_BYTES;
use std::fmt;

/// The secret an invisible mark is bound to, used byte for byte.
///
/// It is never embedded in an image, and its `Debug` output never shows it.
#[derive(Clone)]
pub struct SecretKey(String);

impl SecretKey {
    /// Check a secret without altering it.
    ///
    /// # Errors
    ///
    /// The secret is shorter or longer than accepted.
    pub fn new(secret: impl Into<String>) -> Result<Self, OptionsError> {
        let secret = secret.into();
        let (minimum, maximum) = SECRET_KEY_BYTES.into_inner();
        if secret.len() < minimum {
            return Err(OptionsError::KeyTooShort { minimum });
        }
        if secret.len() > maximum {
            return Err(OptionsError::KeyTooLong { maximum });
        }
        Ok(Self(secret))
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretKey([redacted])")
    }
}
