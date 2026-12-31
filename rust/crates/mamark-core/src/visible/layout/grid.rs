use crate::visible::constants::{
    COLUMN_GAP_FONT_SIZES, DENSITY_SPACING_CEILING, MINIMUM_COLUMN_STRIDE, MINIMUM_ROW_STRIDE,
    OVERRUN_DIVISOR, ROW_STAGGER_DIVISOR, ROW_STAGGER_PERIOD,
};
use crate::visible::stamp::Viewport;

/// One position of the lattice, in source pixels.
#[derive(Clone, Copy)]
pub(super) struct StampCell {
    pub(super) row: u32,
    pub(super) column: u32,
    pub(super) x: i32,
    pub(super) y: i32,
}

/// Staggered lattice of stamp centres, overrunning every edge of the source.
#[derive(Clone, Copy)]
pub(super) struct StampGrid {
    pub(super) stride_x: i32,
    pub(super) stride_y: i32,
    first_x: i32,
    end_x: i32,
    first_y: i32,
    end_y: i32,
}

impl StampGrid {
    pub(super) fn new(viewport: Viewport, mask_width: u32, font_size: u32, density: u8) -> Self {
        let overrun = viewport.width.max(viewport.height) / OVERRUN_DIVISOR;
        let font_size = font_size as i32;
        Self {
            stride_x: (mask_width as i32 + font_size * COLUMN_GAP_FONT_SIZES)
                .max(MINIMUM_COLUMN_STRIDE),
            stride_y: (font_size * (DENSITY_SPACING_CEILING - i32::from(density)))
                .max(MINIMUM_ROW_STRIDE),
            first_x: -(mask_width as i32) - overrun,
            end_x: viewport.width + overrun,
            first_y: -overrun,
            end_y: viewport.height + overrun,
        }
    }

    /// Row by row, left to right.
    pub(super) fn cells(self) -> impl Iterator<Item = StampCell> {
        (self.first_y..self.end_y).step_by(self.stride_y as usize).zip(0_u32..).flat_map(
            move |(y, row)| {
                let stagger =
                    (row % ROW_STAGGER_PERIOD) as i32 * self.stride_x / ROW_STAGGER_DIVISOR;
                (self.first_x + stagger..self.end_x)
                    .step_by(self.stride_x as usize)
                    .zip(0_u32..)
                    .map(move |(x, column)| StampCell { row, column, x, y })
            },
        )
    }
}
