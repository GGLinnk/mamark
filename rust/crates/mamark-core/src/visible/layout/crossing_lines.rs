use crate::visible::constants::{LINE_HALF_WIDTH, LINE_OPACITY_RATIO, PALETTE};
use crate::visible::stamp::blend;
use image::RgbaImage;

/// Draw the two diagonals of the image.
pub(in crate::visible) fn crossing_lines(image: &mut RgbaImage, opacity: f32) {
    let width = image.width() as i32;
    let height = image.height() as i32;
    let longest = width.max(height);
    // The products of a step and a side pass what `i32` holds from a side of 46341 pixels.
    let along =
        |step: i32, side: i32| (i64::from(step) * i64::from(side) / i64::from(longest)) as i32;
    let [falling, rising, ..] = PALETTE;
    for step in 0..longest {
        let x = along(step, width);
        let drop = along(step, height);
        for offset in -LINE_HALF_WIDTH..=LINE_HALF_WIDTH {
            blend(image, x, drop + offset, falling, opacity * LINE_OPACITY_RATIO);
            blend(image, x, height - drop - 1 + offset, rising, opacity * LINE_OPACITY_RATIO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MAXIMUM_RENDERED_SIDE;
    use image::Rgba;

    #[test]
    fn the_diagonals_reach_the_last_column_of_the_longest_side() {
        const PAPER: Rgba<u8> = Rgba([235, 230, 220, 255]);
        let width = MAXIMUM_RENDERED_SIDE;
        let mut image = RgbaImage::from_pixel(width, 4, PAPER);
        crossing_lines(&mut image, 0.8);
        let last = width - 1;
        assert_ne!(*image.get_pixel(last, 3), PAPER, "falling diagonal");
        assert_ne!(*image.get_pixel(last, 0), PAPER, "rising diagonal");
    }
}
