use super::mask::apply;
use crate::codec::Purpose;
use crate::options::VisibleLayer;
use crate::visible::check_font_size;
use crate::{EngineError, ResourceLimits, codec};
use image::RgbaImage;

/// Decode an image and draw the visible layer on it, for an export or an exact preview.
///
/// Rendering happens at source resolution, before any preview downsampling.
pub(crate) fn render_source(
    limits: &ResourceLimits,
    input: &[u8],
    layer: VisibleLayer<'_>,
    font: Option<&[u8]>,
    invisible: bool,
) -> Result<RgbaImage, EngineError> {
    layer.validate()?;
    if let Some(bytes) = font {
        check_font_size(bytes, limits.max_font_bytes)?;
    }
    let mut image = codec::decode(limits, input, Purpose::Drawing { invisible })?;
    codec::flatten_alpha(&mut image);
    apply(&mut image, layer, font)?;
    Ok(image)
}
