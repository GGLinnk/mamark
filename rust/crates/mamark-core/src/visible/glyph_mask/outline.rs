use crate::visible::constants::{
    MAXIMUM_OUTLINE_WIDTH, OUTLINE_HEIGHT_FONT_SIZES, OUTLINE_PADDING, OUTLINE_WIDTH_SLACK,
};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use image::GrayImage;

pub(super) fn draw_outline(text: &str, size: u32, font: &FontRef<'_>) -> GrayImage {
    let scaled = font.as_scaled(PxScale::from(size as f32));
    let advances = text.chars().fold(OUTLINE_WIDTH_SLACK, |width, character| {
        width + scaled.h_advance(font.glyph_id(character))
    });
    let borders = OUTLINE_PADDING + OUTLINE_PADDING;
    let width = advances.ceil() as u32 + borders;
    let height = size * OUTLINE_HEIGHT_FONT_SIZES + borders;
    let mut mask = GrayImage::new(width.min(MAXIMUM_OUTLINE_WIDTH), height);
    let mut cursor = OUTLINE_PADDING as f32;
    let baseline = OUTLINE_PADDING as f32 + scaled.ascent();
    let mut previous = None;
    for character in text.chars() {
        let id = font.glyph_id(character);
        if let Some(previous) = previous {
            cursor += scaled.kern(previous, id);
        }
        let glyph = id.with_scale_and_position(size as f32, point(cursor, baseline));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|column, row, coverage| {
                let x = bounds.min.x as i32 + column as i32;
                let y = bounds.min.y as i32 + row as i32;
                if x >= 0 && y >= 0 && (x as u32) < mask.width() && (y as u32) < mask.height() {
                    let alpha = (coverage * f32::from(u8::MAX)).round() as u8;
                    let pixel = mask.get_pixel_mut(x as u32, y as u32);
                    pixel.0[0] = pixel.0[0].max(alpha);
                }
            });
        }
        cursor += scaled.h_advance(id);
        previous = Some(id);
    }
    mask
}
