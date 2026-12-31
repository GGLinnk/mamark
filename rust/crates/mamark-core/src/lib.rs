//! Local, bounded image watermarking.
#![forbid(unsafe_code)]

mod codec;
mod constants;
mod error;
mod invisible;
mod options;
mod preview;
mod visible;
mod watermark;

pub use codec::{CodecError, input_media_types};
pub use constants::{MAX_FONT_BYTES, MAX_INPUT_BYTES, MAX_PIXELS, MAXIMUM_RENDERED_SIDE};
pub use error::EngineError;
pub use invisible::Verification;
pub use options::{
    Appearance, AppearanceSetting, DENSITY_RANGE, Density, FONT_SIZE_RANGE, FontSize,
    InvisibleMark, Label, MAXIMUM_LABEL_CHARACTERS, MarkOptions, MaximumEdge, OPACITY_RANGE,
    Opacity, OptionsError, PreviewOptions, ResourceLimits, SECRET_KEY_BYTES, SecretKey,
    UncheckedMarkOptions, UncheckedPreviewOptions,
};
pub use preview::{PreparedPreview, PreviewError, preview_png, preview_png_within};
pub use visible::{FontError, UnparsedFont};
pub use watermark::{verify_image, verify_image_within, watermark_png, watermark_png_within};
