use image::RgbaImage;
use image::imageops::{FilterType, resize};

/// Reduce an image so that its longest edge is at most `max_edge`, never enlarging it.
pub(super) fn downscale(image: RgbaImage, max_edge: u32) -> RgbaImage {
    let longest = image.width().max(image.height());
    if longest <= max_edge {
        return image;
    }
    let reduced =
        |side: u32| (u64::from(side) * u64::from(max_edge) / u64::from(longest)).max(1) as u32;
    resize(&image, reduced(image.width()), reduced(image.height()), FilterType::Triangle)
}
