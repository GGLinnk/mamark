use super::constants::{
    BLOCK_PIXELS, BLOCK_SIDE, CARRIER_FREQUENCIES, DCT_ANGLE_DIVISOR, DCT_SCALE, LUMINANCE_WEIGHTS,
};
use crate::constants::COLOR_CHANNELS;
use image::RgbaImage;
use std::f32::consts::PI;

/// Orthonormal DCT-II basis function of one frequency pair `(u, v)` over a block, row by row.
///
/// `basis(x, y) = 1/4 * cos((2x+1) u PI / 16) * cos((2y+1) v PI / 16)`
pub(super) struct DctBasis([f32; BLOCK_PIXELS]);

impl DctBasis {
    /// The basis of each carrier frequency, in carrier order.
    pub(super) fn of_carriers() -> [Self; CARRIER_FREQUENCIES.len()] {
        CARRIER_FREQUENCIES.map(|(u, v)| {
            let side = BLOCK_SIDE as usize;
            let mut basis = [0.0; BLOCK_PIXELS];
            for y in 0..side {
                for x in 0..side {
                    basis[y * side + x] = DCT_SCALE
                        * (((2 * x + 1) as f32 * u as f32 * PI) / DCT_ANGLE_DIVISOR).cos()
                        * (((2 * y + 1) as f32 * v as f32 * PI) / DCT_ANGLE_DIVISOR).cos();
                }
            }
            Self(basis)
        })
    }

    /// Coefficient of the luminance of a block on this basis.
    pub(super) fn coefficient(&self, image: &RgbaImage, block_x: u32, block_y: u32) -> f32 {
        let [red_weight, green_weight, blue_weight] = LUMINANCE_WEIGHTS;
        let mut coefficient = 0.0;
        for dy in 0..BLOCK_SIDE {
            for dx in 0..BLOCK_SIDE {
                let [red, green, blue, _] =
                    image.get_pixel(block_x * BLOCK_SIDE + dx, block_y * BLOCK_SIDE + dy).0;
                let luminance = f32::from(red) * red_weight
                    + f32::from(green) * green_weight
                    + f32::from(blue) * blue_weight;
                coefficient += luminance * self.0[(dy * BLOCK_SIDE + dx) as usize];
            }
        }
        coefficient
    }

    /// Raise the coefficient of a block by `delta`, moving its three colours alike.
    pub(super) fn add(&self, image: &mut RgbaImage, block_x: u32, block_y: u32, delta: f32) {
        for dy in 0..BLOCK_SIDE {
            for dx in 0..BLOCK_SIDE {
                let change = delta * self.0[(dy * BLOCK_SIDE + dx) as usize];
                let pixel =
                    image.get_pixel_mut(block_x * BLOCK_SIDE + dx, block_y * BLOCK_SIDE + dy);
                for component in &mut pixel.0[..COLOR_CHANNELS] {
                    *component = (f32::from(*component) + change)
                        .round()
                        .clamp(0.0, f32::from(u8::MAX)) as u8;
                }
            }
        }
    }
}
