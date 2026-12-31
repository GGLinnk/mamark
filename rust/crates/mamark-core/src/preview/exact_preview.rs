use super::downscale::downscale;
use crate::{EngineError, OptionsError, PreviewOptions, ResourceLimits, codec, visible};

/// Render the exact visible export layer and optionally downsample it for display.
///
/// This does not embed an invisible watermark and never modifies `input`.
/// With no downsampling the returned pixels equal a visible-only export.
///
/// # Errors
///
/// A setting, the font or the image is refused, or the image cannot be read or written.
pub fn preview_png(
    input: &[u8],
    options: &PreviewOptions,
    font: Option<&[u8]>,
) -> Result<Vec<u8>, EngineError> {
    preview_png_within(&ResourceLimits::default(), input, options, font)
}

/// `preview_png` under the given resource limits.
///
/// # Errors
///
/// As `preview_png`.
pub fn preview_png_within(
    limits: &ResourceLimits,
    input: &[u8],
    options: &PreviewOptions,
    font: Option<&[u8]>,
) -> Result<Vec<u8>, EngineError> {
    let max_edge = options.max_edge.value();
    if max_edge > limits.max_preview_edge {
        return Err(OptionsError::PreviewEdgeOutOfRange {
            value: max_edge,
            maximum: limits.max_preview_edge,
        }
        .into());
    }
    let image = visible::render_source(limits, input, options.visible_layer(), font, false)?;
    Ok(codec::encode(downscale(image, max_edge))?)
}
