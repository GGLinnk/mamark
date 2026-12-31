use crate::OptionsError;
use crate::options::constants::DENSITY_RANGE;
use crate::options::defaults;

/// Density level of the stamp grid: the higher, the closer the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Density(u8);

impl Density {
    /// Check a level against `DENSITY_RANGE`.
    ///
    /// # Errors
    ///
    /// The level is outside the accepted range.
    pub fn new(value: u8) -> Result<Self, OptionsError> {
        if !DENSITY_RANGE.contains(&value) {
            let (minimum, maximum) = DENSITY_RANGE.into_inner();
            return Err(OptionsError::DensityOutOfRange { value, minimum, maximum });
        }
        Ok(Self(value))
    }

    /// The checked number.
    pub fn value(self) -> u8 {
        self.0
    }
}

impl Default for Density {
    fn default() -> Self {
        Self(defaults::DENSITY)
    }
}
