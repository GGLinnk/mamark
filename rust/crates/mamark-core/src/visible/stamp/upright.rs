use super::blend::blend;
use super::scanline_span::intersect;
use super::viewport::Viewport;
use crate::visible::constants::{CENTER_DIVISOR, STAMP_BOUND_MARGIN};
use image::{GrayImage, RgbaImage};

/// Blend the mask, rotated around `center` in source pixels.
pub(in crate::visible) fn stamp_upright(
    image: &mut RgbaImage,
    mask: &GrayImage,
    center: (i32, i32),
    degrees: f32,
    color: [u8; 3],
    opacity: f32,
    viewport: Viewport,
) {
    let (center_x, center_y) = center;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half_width = mask.width() as f32 / CENTER_DIVISOR;
    let half_height = mask.height() as f32 / CENTER_DIVISOR;
    let reach_x = cos.abs() * (half_width + STAMP_BOUND_MARGIN)
        + sin.abs() * (half_height + STAMP_BOUND_MARGIN);
    let reach_y = sin.abs() * (half_width + STAMP_BOUND_MARGIN)
        + cos.abs() * (half_height + STAMP_BOUND_MARGIN);
    let (min_x, max_x) =
        viewport.columns(center_x as f32 - reach_x, center_x as f32 + reach_x, image.width());
    let (min_y, max_y) =
        viewport.rows(center_y as f32 - reach_y, center_y as f32 + reach_y, image.height());
    for y in min_y..=max_y {
        let offset_y = y as f32 / viewport.scale_y - center_y as f32;
        let mut span = (min_x as f32, max_x as f32);
        intersect(
            &mut span,
            cos / viewport.scale_x,
            -cos * center_x as f32 + sin * offset_y + half_width,
            -1.0,
            mask.width() as f32,
        );
        intersect(
            &mut span,
            -sin / viewport.scale_x,
            sin * center_x as f32 + cos * offset_y + half_height,
            -1.0,
            mask.height() as f32,
        );
        for x in (span.0.ceil() as i32)..=(span.1.floor() as i32) {
            let offset_x = x as f32 / viewport.scale_x - center_x as f32;
            let mask_x = (cos * offset_x + sin * offset_y + half_width).round() as i32;
            let mask_y = (-sin * offset_x + cos * offset_y + half_height).round() as i32;
            if mask_x >= 0
                && mask_y >= 0
                && (mask_x as u32) < mask.width()
                && (mask_y as u32) < mask.height()
            {
                let coverage = f32::from(mask.get_pixel(mask_x as u32, mask_y as u32).0[0])
                    / f32::from(u8::MAX);
                if coverage > 0.0 {
                    blend(image, x, y, color, opacity * coverage);
                }
            }
        }
    }
}
