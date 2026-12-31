//! Sampling of one glyph mask into the image.
mod blend;
mod scanline_span;
mod shaped;
mod upright;
mod viewport;

pub(super) use blend::blend;
pub(super) use shaped::StampShape;
pub(super) use upright::stamp_upright;
pub(super) use viewport::Viewport;
