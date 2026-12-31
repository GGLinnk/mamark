use image::ImageFormat;

/// Default bound of a compressed input, large enough for a PNG exported at the pixel bound.
pub const MAX_INPUT_BYTES: usize = 192 * 1024 * 1024;
/// Default bound of a local font file.
pub const MAX_FONT_BYTES: usize = 8 * 1024 * 1024;
/// Longest side of an image a mark is drawn on, whatever `ResourceLimits::max_image_side` allows.
///
/// The renderer places stamps up to one and a half times that far, through `f32`, exact up to 2^24.
pub const MAXIMUM_RENDERED_SIDE: u32 = 1 << 23;
/// Default bound of the decoded pixels.
pub const MAX_PIXELS: u64 = 40_000_000;
/// Default bound of the width and of the height of an image.
pub(crate) const MAX_IMAGE_SIDE: u32 = 32_768;
/// Default bound of one allocation of the decoding, in bytes.
pub(crate) const MAX_DECODE_ALLOCATION_BYTES: u64 = 512 * 1024 * 1024;
/// Default bound of the longest edge of an exact preview.
pub(crate) const MAX_PREVIEW_EDGE: u32 = 4096;
/// Default bound of the longest edge an interactive session retains.
pub(crate) const MAX_SESSION_EDGE: u32 = 2048;
/// Encodings an input may have.
pub(crate) const INPUT_FORMATS: [ImageFormat; 3] =
    [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP];
/// Bytes of a pixel of the image the engine works on: red, green, blue and alpha.
pub(crate) const CHANNELS_WITH_ALPHA: u64 = 4;
/// Red, green and blue: the channels of a pixel before its alpha.
pub(crate) const COLOR_CHANNELS: usize = 3;
/// Length of a SHA-256 digest.
pub(crate) const SHA256_BYTES: usize = 32;
