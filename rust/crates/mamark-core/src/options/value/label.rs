use crate::OptionsError;
use crate::options::constants::MAXIMUM_LABEL_CHARACTERS;
use crate::options::defaults;
use std::fmt;

/// The text of a mark, printed and signed byte for byte.
///
/// Its `Debug` output never shows the text.
#[derive(Clone, PartialEq, Eq)]
pub struct Label(String);

impl Label {
    /// Check a text without altering it.
    ///
    /// # Errors
    ///
    /// The text is blank or longer than a mark accepts.
    pub fn new(text: impl Into<String>) -> Result<Self, OptionsError> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err(OptionsError::BlankLabel);
        }
        let characters = text.chars().count();
        if characters > MAXIMUM_LABEL_CHARACTERS {
            return Err(OptionsError::LabelTooLong {
                characters,
                maximum: MAXIMUM_LABEL_CHARACTERS,
            });
        }
        Ok(Self(text))
    }

    /// The text as it was given.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for Label {
    fn default() -> Self {
        Self(defaults::LABEL.to_owned())
    }
}

impl fmt::Debug for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Label([redacted])")
    }
}
