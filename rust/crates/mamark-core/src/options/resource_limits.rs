use crate::constants::{
    MAX_DECODE_ALLOCATION_BYTES, MAX_IMAGE_SIDE, MAX_PREVIEW_EDGE, MAX_SESSION_EDGE,
};
use crate::{MAX_FONT_BYTES, MAX_INPUT_BYTES, MAX_PIXELS};

/// Bounds that protect the process from a large request, each of which can be raised or lowered.
///
/// ```
/// use mamark_core::ResourceLimits;
///
/// let limits = ResourceLimits { max_pixels: 100_000_000, ..Default::default() };
/// assert!(limits.max_pixels > ResourceLimits::default().max_pixels);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceLimits {
    /// Compressed input, in bytes.
    pub max_input_bytes: usize,
    /// Local font file, in bytes.
    pub max_font_bytes: usize,
    /// Decoded pixels.
    pub max_pixels: u64,
    /// Width and height of an image, in pixels; see also: `MAXIMUM_RENDERED_SIDE`.
    pub max_image_side: u32,
    /// One allocation of the decoding, in bytes: the stored image, and the four channel one.
    pub max_decode_allocation_bytes: u64,
    /// Longest edge of an exact preview, in pixels.
    pub max_preview_edge: u32,
    /// Longest edge an interactive session retains, in pixels.
    pub max_session_edge: u32,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: MAX_INPUT_BYTES,
            max_font_bytes: MAX_FONT_BYTES,
            max_pixels: MAX_PIXELS,
            max_image_side: MAX_IMAGE_SIDE,
            max_decode_allocation_bytes: MAX_DECODE_ALLOCATION_BYTES,
            max_preview_edge: MAX_PREVIEW_EDGE,
            max_session_edge: MAX_SESSION_EDGE,
        }
    }
}
