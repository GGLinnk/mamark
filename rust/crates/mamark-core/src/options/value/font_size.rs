use crate::OptionsError;
use crate::options::constants::FONT_SIZE_RANGE;
use crate::options::defaults;

/// Size of the stamped text, in source-image pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontSize(u32);

impl FontSize {
    /// Check a size against `FONT_SIZE_RANGE`.
    ///
    /// # Errors
    ///
    /// The size is outside the accepted range.
    pub fn new(value: u32) -> Result<Self, OptionsError> {
        if !FONT_SIZE_RANGE.contains(&value) {
            let (minimum, maximum) = FONT_SIZE_RANGE.into_inner();
            return Err(OptionsError::FontSizeOutOfRange { value, minimum, maximum });
        }
        Ok(Self(value))
    }

    /// The checked number.
    pub fn value(self) -> u32 {
        self.0
    }
}

impl Default for FontSize {
    fn default() -> Self {
        Self(defaults::FONT_SIZE)
    }
}
