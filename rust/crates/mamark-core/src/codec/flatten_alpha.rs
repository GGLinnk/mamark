use super::constants::{COMPOSITE_ROUNDING, OPAQUE_ALPHA};
use crate::constants::COLOR_CHANNELS;
use image::RgbaImage;

pub(crate) fn flatten_alpha(image: &mut RgbaImage) {
    // A copy of an ID should not retain hidden RGB data in transparent pixels.
    for pixel in image.pixels_mut() {
        let alpha = u32::from(pixel[COLOR_CHANNELS]);
        for value in &mut pixel.0[..COLOR_CHANNELS] {
            // Composite over white.
            let composite = u32::from(*value) * alpha
                + OPAQUE_ALPHA * (OPAQUE_ALPHA - alpha)
                + COMPOSITE_ROUNDING;
            *value = (composite / OPAQUE_ALPHA) as u8;
        }
        pixel[COLOR_CHANNELS] = u8::MAX;
    }
}
