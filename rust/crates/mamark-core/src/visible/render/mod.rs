//! Drawing of the visible layer, from the source bytes or on a retained image.
mod mask;
mod source;

pub(crate) use mask::apply_mask;
pub(crate) use source::render_source;
