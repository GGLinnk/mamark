use crate::CodecError;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageEncoder, ImageFormat, RgbaImage};
use std::io::Cursor;

pub(crate) fn encode(image: RgbaImage) -> Result<Vec<u8>, CodecError> {
    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut output, ImageFormat::Png)
        .map_err(CodecError::Encode)?;
    Ok(output.into_inner())
}

/// Lossless PNG that favours speed over size.
pub(crate) fn encode_for_display(image: &RgbaImage) -> Result<Vec<u8>, CodecError> {
    let mut output = Vec::new();
    PngEncoder::new_with_quality(&mut output, CompressionType::Fast, FilterType::Sub)
        .write_image(image.as_raw(), image.width(), image.height(), ExtendedColorType::Rgba8)
        .map_err(CodecError::Encode)?;
    Ok(output)
}
