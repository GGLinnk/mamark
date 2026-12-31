use super::blend::blend;
use super::scanline_span::intersect;
use super::viewport::Viewport;
use crate::visible::constants::{
    CENTER_DIVISOR, SHAPE_BOUND_ROUNDING_MARGIN, SHAPE_SAMPLE_MARGIN, WAVE_BAND_MARGIN,
    WAVE_CYCLES_PER_LABEL,
};
use image::{GrayImage, RgbaImage};

/// One seeded stamp: its centre in source pixels and its distortions.
pub(in crate::visible) struct StampShape {
    pub(in crate::visible) x: i32,
    pub(in crate::visible) y: i32,
    pub(in crate::visible) degrees: f32,
    pub(in crate::visible) scale: f32,
    /// Amplitude of the baseline wave, in source pixels.
    pub(in crate::visible) wave: f32,
    pub(in crate::visible) phase: f32,
    pub(in crate::visible) slant: f32,
    pub(in crate::visible) bold: bool,
    pub(in crate::visible) color: [u8; 3],
    pub(in crate::visible) opacity: f32,
}

impl StampShape {
    /// Blend the mask distorted by this shape.
    pub(in crate::visible) fn stamp(
        &self,
        image: &mut RgbaImage,
        mask: &GrayImage,
        viewport: Viewport,
    ) {
        let (sin, cos) = self.degrees.to_radians().sin_cos();
        let half_width = mask.width() as f32 / CENTER_DIVISOR;
        let half_height = mask.height() as f32 / CENTER_DIVISOR;
        // Tight rotated bounds avoid scanning a large circle around a long text strip.
        let local_height = half_height + self.wave + SHAPE_SAMPLE_MARGIN;
        let local_width = half_width + self.slant.abs() * local_height + SHAPE_SAMPLE_MARGIN;
        let reach_x = ((cos.abs() * local_width + sin.abs() * local_height) * self.scale).ceil()
            as i32
            + SHAPE_BOUND_ROUNDING_MARGIN;
        let reach_y = ((sin.abs() * local_width + cos.abs() * local_height) * self.scale).ceil()
            as i32
            + SHAPE_BOUND_ROUNDING_MARGIN;
        let (min_x, max_x) =
            viewport.columns((self.x - reach_x) as f32, (self.x + reach_x) as f32, image.width());
        let (min_y, max_y) =
            viewport.rows((self.y - reach_y) as f32, (self.y + reach_y) as f32, image.height());
        for y in min_y..=max_y {
            let offset_y = (y as f32 / viewport.scale_y - self.y as f32) / self.scale;
            let column_slope = 1.0 / (viewport.scale_x * self.scale);
            let column_origin = -(self.x as f32) / self.scale;
            let mut span = (min_x as f32, max_x as f32);
            // Empty corners of the rotated box are rejected before any trigonometry or blending.
            intersect(
                &mut span,
                (cos + self.slant * sin) * column_slope,
                (cos + self.slant * sin) * column_origin
                    + (sin - self.slant * cos) * offset_y
                    + half_width,
                -1.0,
                mask.width() as f32,
            );
            intersect(
                &mut span,
                -sin * column_slope,
                -sin * column_origin + cos * offset_y,
                -half_height - self.wave - WAVE_BAND_MARGIN,
                half_height + self.wave + WAVE_BAND_MARGIN,
            );
            for x in (span.0.ceil() as i32)..=(span.1.floor() as i32) {
                let offset_x = (x as f32 / viewport.scale_x - self.x as f32) / self.scale;
                let local_y = -sin * offset_x + cos * offset_y;
                let along = cos * offset_x + sin * offset_y - self.slant * local_y + half_width;
                let across = local_y + half_height
                    - self.wave
                        * (along / mask.width().max(1) as f32
                            * std::f32::consts::TAU
                            * WAVE_CYCLES_PER_LABEL
                            + self.phase)
                            .sin();
                let mask_x = along.round() as i32;
                let mask_y = across.round() as i32;
                if mask_x < 0
                    || mask_y < 0
                    || mask_x >= mask.width() as i32
                    || mask_y >= mask.height() as i32
                {
                    continue;
                }
                let (mask_x, mask_y) = (mask_x as u32, mask_y as u32);
                let mut coverage = mask.get_pixel(mask_x, mask_y).0[0];
                if self.bold && mask_x > 0 {
                    coverage = coverage.max(mask.get_pixel(mask_x - 1, mask_y).0[0]);
                }
                if coverage != 0 {
                    let alpha = self.opacity * f32::from(coverage) / f32::from(u8::MAX);
                    blend(image, x, y, self.color, alpha);
                }
            }
        }
    }
}
