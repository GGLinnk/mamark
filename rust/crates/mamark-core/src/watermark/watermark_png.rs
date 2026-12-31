use crate::{
    EngineError, InvisibleMark, MarkOptions, OptionsError, ResourceLimits, codec, invisible,
    visible,
};

/// Produce an opaque, metadata-free PNG without modifying the source buffer.
///
/// # Errors
///
/// A setting, the font or the image is refused, or the image cannot be read, marked or written.
pub fn watermark_png(
    input: &[u8],
    options: &MarkOptions,
    font: Option<&[u8]>,
) -> Result<Vec<u8>, EngineError> {
    watermark_png_within(&ResourceLimits::default(), input, options, font)
}

/// `watermark_png` under the given resource limits.
///
/// # Errors
///
/// As `watermark_png`.
pub fn watermark_png_within(
    limits: &ResourceLimits,
    input: &[u8],
    options: &MarkOptions,
    font: Option<&[u8]>,
) -> Result<Vec<u8>, EngineError> {
    options.validate()?;
    let key = match &options.invisible_mark {
        InvisibleMark::Keyed(key) => Some(key),
        InvisibleMark::Disabled => None,
        InvisibleMark::KeyMissing => return Err(OptionsError::MissingKey.into()),
    };
    let mut image =
        visible::render_source(limits, input, options.visible_layer(), font, key.is_some())?;
    if let Some(key) = key {
        invisible::embed(&mut image, &options.label, key);
    }
    Ok(codec::encode(image)?)
}
