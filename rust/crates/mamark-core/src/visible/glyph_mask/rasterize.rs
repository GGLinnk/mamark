use super::bitmap::draw_bitmap;
use super::outline::draw_outline;
use super::parse_font::parse_font;
use crate::FontError;
use image::GrayImage;

/// Ink coverage of a label, drawn with the local font or with the built-in one without it.
///
/// An empty font means no font.
pub(crate) fn rasterize(
    label: &str,
    font_size: u32,
    font: Option<&[u8]>,
) -> Result<GrayImage, FontError> {
    match font {
        Some(bytes) if !bytes.is_empty() => Ok(draw_outline(label, font_size, &parse_font(bytes)?)),
        _ => Ok(draw_bitmap(label, font_size)),
    }
}
