use crate::FontError;
use crate::options::VisibleLayer;
use crate::visible::glyph_mask::rasterize;
use crate::visible::layout::{crossing_lines, draw_uniform, draw_varied};
use crate::visible::stamp::Viewport;
use image::{GrayImage, RgbaImage};

pub(super) fn apply(
    image: &mut RgbaImage,
    layer: VisibleLayer<'_>,
    font: Option<&[u8]>,
) -> Result<(), FontError> {
    let mask = rasterize(layer.label.as_str(), layer.font_size.value(), font)?;
    let dimensions = image.dimensions();
    apply_mask(image, layer, &mask, dimensions);
    Ok(())
}

/// Draw the layer with its glyph mask, placed in the coordinates of the source.
pub(crate) fn apply_mask(
    image: &mut RgbaImage,
    layer: VisibleLayer<'_>,
    mask: &GrayImage,
    source: (u32, u32),
) {
    let viewport = Viewport::new(source, image.dimensions());
    if let Some(appearance) = layer.appearance {
        draw_varied(image, layer, mask, appearance, viewport);
        return;
    }
    draw_uniform(image, layer, mask, viewport);
    if layer.crossed {
        crossing_lines(image, layer.opacity.value());
    }
}
