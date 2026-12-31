//! Synthetic images and settings shared by the integration tests.

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use mamark_core::{
    Appearance, AppearanceSetting, InvisibleMark, Label, MarkOptions, MaximumEdge, SecretKey,
};
use std::io::Cursor;

pub const KEY: &str = "synthetic-test-secret-0123456789abcdef";

pub fn png(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let image = RgbaImage::from_fn(width, height, |x, y| Rgba(pixel(x, y)));
    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image).write_to(&mut output, ImageFormat::Png).unwrap();
    output.into_inner()
}

pub fn flat_png(width: u32, height: u32) -> Vec<u8> {
    png(width, height, |_, _| [235, 230, 220, 255])
}

pub fn decoded(png: &[u8]) -> RgbaImage {
    image::load_from_memory(png).unwrap().into_rgba8()
}

pub fn label(text: &str) -> Label {
    Label::new(text).unwrap()
}

pub fn key(secret: &str) -> SecretKey {
    SecretKey::new(secret).unwrap()
}

pub fn edge(value: u32) -> MaximumEdge {
    MaximumEdge::new(value).unwrap()
}

pub fn keyed(text: &str) -> MarkOptions {
    MarkOptions {
        label: label(text),
        invisible_mark: InvisibleMark::Keyed(key(KEY)),
        ..Default::default()
    }
}

/// The default appearance with one bounded setting changed.
pub fn appearance_with(setting: AppearanceSetting, value: f32) -> Appearance {
    let mut appearance = Appearance::default();
    *match setting {
        AppearanceSetting::Angle => &mut appearance.angle,
        AppearanceSetting::AngleJitter => &mut appearance.angle_jitter,
        AppearanceSetting::SpacingJitter => &mut appearance.spacing_jitter,
        AppearanceSetting::SizeJitter => &mut appearance.size_jitter,
        AppearanceSetting::Wave => &mut appearance.wave,
        AppearanceSetting::ColorJitter => &mut appearance.color_jitter,
        AppearanceSetting::OpacityJitter => &mut appearance.opacity_jitter,
    } = value;
    appearance
}

pub fn visible_only() -> MarkOptions {
    MarkOptions { invisible_mark: InvisibleMark::Disabled, ..Default::default() }
}
