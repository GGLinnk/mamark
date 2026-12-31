use super::Purpose;
use crate::constants::{CHANNELS_WITH_ALPHA, INPUT_FORMATS, MAXIMUM_RENDERED_SIDE};
use crate::invisible::{BLOCK_SIDE, MINIMUM_CARRIER_BLOCKS};
use crate::{CodecError, ResourceLimits};
use image::error::LimitErrorKind;
use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, Limits, RgbaImage};
use std::io::Cursor;

pub(crate) fn decode(
    limits: &ResourceLimits,
    input: &[u8],
    purpose: Purpose,
) -> Result<RgbaImage, CodecError> {
    if input.len() > limits.max_input_bytes {
        return Err(CodecError::InputTooLarge {
            bytes: input.len(),
            maximum: limits.max_input_bytes,
        });
    }
    let mut reader = ImageReader::new(Cursor::new(input))
        .with_guessed_format()
        .map_err(CodecError::UnreadableInput)?;
    if !reader.format().is_some_and(|format| INPUT_FORMATS.contains(&format)) {
        return Err(CodecError::UnsupportedFormat);
    }
    // The sides are not given to the decoder, so that their refusal is this crate's and names them.
    let mut decoder_limits = Limits::default();
    decoder_limits.max_alloc = Some(limits.max_decode_allocation_bytes);
    reader.limits(decoder_limits);
    let refused = |error| refusal(limits, error);
    let mut decoder = reader.into_decoder().map_err(refused)?;
    let (width, height) = decoder.dimensions();
    if width.max(height) > limits.max_image_side {
        return Err(CodecError::SideTooLong { width, height, maximum: limits.max_image_side });
    }
    if purpose.draws() && width.max(height) > MAXIMUM_RENDERED_SIDE {
        return Err(CodecError::SideNotRenderable {
            width,
            height,
            maximum: MAXIMUM_RENDERED_SIDE,
        });
    }
    // Dimensions are checked before any pixel is allocated.
    if u64::from(width) * u64::from(height) > limits.max_pixels {
        return Err(CodecError::TooManyPixels { width, height, maximum: limits.max_pixels });
    }
    if width == 0 || height == 0 {
        return Err(CodecError::NoPixels { width, height });
    }
    let blocks = u64::from(width / BLOCK_SIDE) * u64::from(height / BLOCK_SIDE);
    if purpose.needs_carriers() && blocks < MINIMUM_CARRIER_BLOCKS {
        return Err(CodecError::TooFewCarrierBlocks { blocks, minimum: MINIMUM_CARRIER_BLOCKS });
    }
    // The decoder fills the decoded image without counting it against its bound.
    // The image is then worked on with four channels, whatever the file stores.
    let maximum = largest_allocation(limits);
    let worked_on = (u64::from(width) * u64::from(height)).checked_mul(CHANNELS_WITH_ALPHA);
    if decoder.total_bytes() > maximum || worked_on.is_none_or(|bytes| bytes > maximum) {
        return Err(CodecError::DecodingTooLarge { maximum, source: None });
    }
    let orientation = decoder.orientation().map_err(refused)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(refused)?;
    image.apply_orientation(orientation);
    Ok(image.into_rgba8())
}

/// The cause of a decoder error: the memory bound when it stopped the decoder, else the decoding.
fn refusal(limits: &ResourceLimits, error: ImageError) -> CodecError {
    match &error {
        ImageError::Limits(limit) if matches!(limit.kind(), LimitErrorKind::InsufficientMemory) => {
            CodecError::DecodingTooLarge {
                maximum: largest_allocation(limits),
                source: Some(error),
            }
        }
        _ => CodecError::Decode(error),
    }
}

/// Bytes of the largest allocation decoding may make.
fn largest_allocation(limits: &ResourceLimits) -> u64 {
    // No allocation passes `isize::MAX` bytes, whatever the bound says.
    limits.max_decode_allocation_bytes.min(isize::MAX as u64)
}
