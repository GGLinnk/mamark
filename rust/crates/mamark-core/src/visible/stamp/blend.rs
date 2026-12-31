use crate::constants::COLOR_CHANNELS;
use image::RgbaImage;

/// Mix `color` into one pixel; a position outside the image is ignored.
pub(in crate::visible) fn blend(image: &mut RgbaImage, x: i32, y: i32, color: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= image.width() as i32 || y >= image.height() as i32 {
        return;
    }
    let pixel = image.get_pixel_mut(x as u32, y as u32);
    for (channel, value) in pixel.0[..COLOR_CHANNELS].iter_mut().zip(color) {
        *channel = (f32::from(*channel) * (1.0 - alpha) + f32::from(value) * alpha)
            .round()
            .clamp(0.0, f32::from(u8::MAX)) as u8;
    }
}
