use super::grid::StampGrid;
use super::layer::StampLayer;
use crate::options::VisibleLayer;
use crate::visible::constants::{
    CROSSING_COLOR_SHIFT, CROSSING_OPACITY_RATIO, CROSSING_SHIFT_DIVISOR, PALETTE,
    UNIFORM_ANGLE_DEGREES, UNIFORM_CROSSING_ANGLE_DEGREES,
};
use crate::visible::stamp::{Viewport, stamp_upright};
use image::{GrayImage, RgbaImage};

pub(in crate::visible) fn draw_uniform(
    image: &mut RgbaImage,
    layer: VisibleLayer<'_>,
    mask: &GrayImage,
    viewport: Viewport,
) {
    let grid =
        StampGrid::new(viewport, mask.width(), layer.font_size.value(), layer.density.value());
    for cell in grid.cells() {
        let color_index = cell.row + cell.column;
        for stamp_layer in StampLayer::of_cell(cell, layer.crossed) {
            let (x, degrees, color_index, opacity) = match stamp_layer {
                StampLayer::Main => {
                    (cell.x, UNIFORM_ANGLE_DEGREES, color_index, layer.opacity.value())
                }
                StampLayer::Crossing => (
                    cell.x + grid.stride_x / CROSSING_SHIFT_DIVISOR,
                    UNIFORM_CROSSING_ANGLE_DEGREES,
                    color_index + CROSSING_COLOR_SHIFT,
                    layer.opacity.value() * CROSSING_OPACITY_RATIO,
                ),
            };
            let color = PALETTE[color_index as usize % PALETTE.len()];
            stamp_upright(image, mask, (x, cell.y), degrees, color, opacity, viewport);
        }
    }
}
