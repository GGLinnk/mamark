//! Seeded layout: each stamp varies with a digest of its cell.
use super::grid::StampGrid;
use super::layer::StampLayer;
use crate::Appearance;
use crate::constants::SHA256_BYTES;
use crate::options::VisibleLayer;
use crate::visible::constants::{
    APPEARANCE_DOMAIN, COLOR_JITTER_AMPLITUDE, CROSSING_OPACITY_RATIO, CROSSING_SHIFT_DIVISOR,
    JITTER_HALF_RANGE, MAXIMUM_SLANT, PALETTE, SPACING_JITTER_RATIO, VARIED_MAXIMUM_OPACITY,
    VARIED_MINIMUM_OPACITY,
};
use crate::visible::stamp::{StampShape, Viewport};
use image::{GrayImage, RgbaImage};
use sha2::{Digest, Sha256};

pub(in crate::visible) fn draw_varied(
    image: &mut RgbaImage,
    layer: VisibleLayer<'_>,
    mask: &GrayImage,
    style: &Appearance,
    viewport: Viewport,
) {
    let grid =
        StampGrid::new(viewport, mask.width(), layer.font_size.value(), layer.density.value());
    for cell in grid.cells() {
        for &stamp_layer in StampLayer::of_cell(cell, layer.crossed) {
            // Application layout selection, never secret generation.
            let mut digest = Sha256::new();
            digest.update(APPEARANCE_DOMAIN);
            digest.update(style.seed.to_le_bytes());
            digest.update(cell.row.to_le_bytes());
            digest.update(cell.column.to_le_bytes());
            digest.update([stamp_layer as u8]);
            let [
                palette,
                red,
                green,
                blue,
                shift_x,
                shift_y,
                angle,
                scale,
                phase,
                slant,
                weight,
                opacity,
                ..,
            ]: [u8; SHA256_BYTES] = digest.finalize().into();
            let jitter = |byte: u8| f32::from(byte) / JITTER_HALF_RANGE - 1.0;

            let mut color = PALETTE[usize::from(palette) % PALETTE.len()];
            for (channel, byte) in color.iter_mut().zip([red, green, blue]) {
                *channel = (f32::from(*channel)
                    + jitter(byte) * COLOR_JITTER_AMPLITUDE * style.color_jitter)
                    .round()
                    .clamp(0.0, f32::from(u8::MAX)) as u8;
            }
            let (column_shift, base_angle, opacity_ratio) = match stamp_layer {
                StampLayer::Main => (0, style.angle, 1.0),
                StampLayer::Crossing => {
                    (grid.stride_x / CROSSING_SHIFT_DIVISOR, -style.angle, CROSSING_OPACITY_RATIO)
                }
            };
            let shape = StampShape {
                x: cell.x
                    + column_shift
                    + (jitter(shift_x)
                        * grid.stride_x as f32
                        * style.spacing_jitter
                        * SPACING_JITTER_RATIO) as i32,
                y: cell.y
                    + (jitter(shift_y)
                        * grid.stride_y as f32
                        * style.spacing_jitter
                        * SPACING_JITTER_RATIO) as i32,
                degrees: base_angle + jitter(angle) * style.angle_jitter,
                scale: 1.0 + jitter(scale) * style.size_jitter,
                wave: layer.font_size.value() as f32 * style.wave,
                phase: jitter(phase) * std::f32::consts::PI,
                slant: if style.vary_slant { jitter(slant) * MAXIMUM_SLANT } else { 0.0 },
                bold: style.vary_weight && weight & 1 != 0,
                color,
                opacity: (layer.opacity.value()
                    * (1.0 + jitter(opacity) * style.opacity_jitter)
                    * opacity_ratio)
                    .clamp(VARIED_MINIMUM_OPACITY, VARIED_MAXIMUM_OPACITY),
            };
            shape.stamp(image, mask, viewport);
        }
    }
}
