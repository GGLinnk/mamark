use crate::visible::constants::{
    BITMAP_ADVANCE, BITMAP_FALLBACK_CHARACTER, BITMAP_GLYPH_SIDE, BITMAP_LINE_HEIGHT,
    BITMAP_MINIMUM_SCALE,
};
use font8x8::{BASIC_FONTS, LATIN_FONTS, UnicodeFonts};
use image::{GrayImage, Luma};

pub(super) fn draw_bitmap(text: &str, size: u32) -> GrayImage {
    let scale = (size / BITMAP_GLYPH_SIDE).max(BITMAP_MINIMUM_SCALE);
    let characters: Vec<_> = text.chars().collect();
    let mut mask = GrayImage::new(
        (characters.len() as u32 * (BITMAP_ADVANCE * scale)).max(1),
        BITMAP_LINE_HEIGHT * scale,
    );
    for (index, character) in characters.into_iter().enumerate() {
        let glyph = BASIC_FONTS
            .get(character)
            .or_else(|| LATIN_FONTS.get(character))
            .or_else(|| BASIC_FONTS.get(BITMAP_FALLBACK_CHARACTER))
            .unwrap_or_default();
        let origin_x = index as u32 * (BITMAP_ADVANCE * scale);
        for (row, columns) in glyph.iter().enumerate() {
            for column in 0..BITMAP_GLYPH_SIDE {
                if *columns & (1_u8 << column) != 0 {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            mask.put_pixel(
                                origin_x + column * scale + dx,
                                row as u32 * scale + dy + scale,
                                Luma([u8::MAX]),
                            );
                        }
                    }
                }
            }
        }
    }
    mask
}
