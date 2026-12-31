//! Repeated diagonal text and crossing marks.
//! Optional font bytes stay local.

mod constants;
mod error;
mod glyph_mask;
mod layout;
mod render;
mod stamp;

pub use error::{FontError, UnparsedFont};
pub(crate) use glyph_mask::{check_font_size, parse_font, rasterize};
pub(crate) use render::{apply_mask, render_source};
