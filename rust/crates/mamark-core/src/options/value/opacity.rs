use crate::OptionsError;
use crate::options::constants::OPACITY_RANGE;
use crate::options::defaults;

/// Opacity of the visible layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opacity(f32);

impl Opacity {
    /// Check a value against `OPACITY_RANGE`.
    ///
    /// # Errors
    ///
    /// The value is not a number of the accepted range.
    pub fn new(value: f32) -> Result<Self, OptionsError> {
        if !value.is_finite() || !OPACITY_RANGE.contains(&value) {
            let (minimum, maximum) = OPACITY_RANGE.into_inner();
            return Err(OptionsError::OpacityOutOfRange { value, minimum, maximum });
        }
        Ok(Self(value))
    }

    /// The checked number.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl Default for Opacity {
    fn default() -> Self {
        Self(defaults::OPACITY)
    }
}
