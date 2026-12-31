/// Alpha value of an opaque pixel.
pub(super) const OPAQUE_ALPHA: u32 = u8::MAX as u32;
/// Added before the division so that compositing rounds to the nearest value.
pub(super) const COMPOSITE_ROUNDING: u32 = OPAQUE_ALPHA / 2;
