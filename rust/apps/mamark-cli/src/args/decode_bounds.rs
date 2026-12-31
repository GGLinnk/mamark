use clap::Args;
use mamark_core::{MAXIMUM_RENDERED_SIDE, ResourceLimits};

/// Bounds applied to an image before and while it is decoded.
#[derive(Args)]
pub struct DecodeBounds {
    /// Largest compressed image, in bytes.
    #[arg(
        long,
        env = "MAMARK_MAX_INPUT_BYTES",
        hide_env_values = true,
        default_value_t = ResourceLimits::default().max_input_bytes,
        value_parser = str::parse::<usize>
    )]
    max_input_bytes: usize,
    /// Most decoded pixels.
    #[arg(
        long,
        env = "MAMARK_MAX_PIXELS",
        hide_env_values = true,
        default_value_t = ResourceLimits::default().max_pixels,
        value_parser = str::parse::<u64>
    )]
    max_pixels: u64,
    #[arg(
        long,
        help = format!("Largest width or height, in pixels; no mark is drawn past {MAXIMUM_RENDERED_SIDE}"),
        env = "MAMARK_MAX_IMAGE_SIDE",
        hide_env_values = true,
        default_value_t = ResourceLimits::default().max_image_side,
        value_parser = str::parse::<u32>
    )]
    max_image_side: u32,
    /// Largest allocation made to decode, in bytes.
    #[arg(
        long,
        env = "MAMARK_MAX_DECODE_ALLOCATION_BYTES",
        hide_env_values = true,
        default_value_t = ResourceLimits::default().max_decode_allocation_bytes,
        value_parser = str::parse::<u64>
    )]
    max_decode_allocation_bytes: u64,
}

impl From<DecodeBounds> for ResourceLimits {
    fn from(bounds: DecodeBounds) -> Self {
        Self {
            max_input_bytes: bounds.max_input_bytes,
            max_pixels: bounds.max_pixels,
            max_image_side: bounds.max_image_side,
            max_decode_allocation_bytes: bounds.max_decode_allocation_bytes,
            ..Self::default()
        }
    }
}
