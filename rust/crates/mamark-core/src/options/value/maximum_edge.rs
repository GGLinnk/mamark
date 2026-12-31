use crate::OptionsError;
use crate::options::defaults;

/// Longest edge of a preview, in pixels; a smaller image is never enlarged.
///
/// The upper bound belongs to the operation that uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaximumEdge(u32);

impl MaximumEdge {
    /// # Errors
    ///
    /// The edge is zero.
    pub fn new(value: u32) -> Result<Self, OptionsError> {
        if value == 0 {
            return Err(OptionsError::NoPreviewEdge);
        }
        Ok(Self(value))
    }

    /// The checked number.
    pub fn value(self) -> u32 {
        self.0
    }
}

impl Default for MaximumEdge {
    fn default() -> Self {
        Self(defaults::PREVIEW_EDGE)
    }
}
