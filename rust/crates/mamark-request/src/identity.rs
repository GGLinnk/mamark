use mamark_core::{Label, OptionsError, SecretKey};
use serde::Deserialize;
use std::fmt;

/// Label and secret a mark is verified with, as a request writes them.
///
/// Its `Debug` output shows neither.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// See `mamark_core::Label`.
    pub label: String,
    /// See `mamark_core::SecretKey`.
    pub key: String,
}

impl Identity {
    /// The checked label and secret.
    ///
    /// # Errors
    ///
    /// The label or the secret is refused.
    pub fn check(self) -> Result<(Label, SecretKey), OptionsError> {
        Ok((Label::new(self.label)?, SecretKey::new(self.key)?))
    }
}

impl fmt::Debug for Identity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Identity([redacted])")
    }
}
