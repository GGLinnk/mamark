//! Visible-only previews.
//! No secret, hidden tag, disk access or UI dependency.

mod downscale;
mod error;
mod exact_preview;
mod glyph_cache;
mod prepared_preview;

pub use error::PreviewError;
pub use exact_preview::{preview_png, preview_png_within};
pub use prepared_preview::PreparedPreview;
