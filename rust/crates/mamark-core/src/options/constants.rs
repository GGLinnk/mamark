use std::ops::RangeInclusive;

/// Longest label a mark accepts, in Unicode characters.
pub const MAXIMUM_LABEL_CHARACTERS: usize = 240;
/// Lengths the secret key of an invisible mark may have, in UTF-8 bytes.
pub const SECRET_KEY_BYTES: RangeInclusive<usize> = 24..=1024;
/// Opacities the visible layer accepts, as a ratio: from faint to mostly covering.
pub const OPACITY_RANGE: RangeInclusive<f32> = 0.1..=0.8;
/// Density levels the stamp grid accepts.
pub const DENSITY_RANGE: RangeInclusive<u8> = 1..=5;
/// Font sizes a text accepts, in source-image pixels.
pub const FONT_SIZE_RANGE: RangeInclusive<u32> = 14..=100;

/// Rotation of the seeded stamps, in degrees.
pub(super) const ANGLE_RANGE: RangeInclusive<f32> = -80.0..=80.0;
/// Random rotation added to each stamp, in degrees.
pub(super) const ANGLE_JITTER_RANGE: RangeInclusive<f32> = 0.0..=45.0;
/// Spacing jitter; a stamp moves by at most half this share of the grid stride.
pub(super) const SPACING_JITTER_RANGE: RangeInclusive<f32> = 0.0..=0.5;
/// Random size change of each stamp, relative to its size.
pub(super) const SIZE_JITTER_RANGE: RangeInclusive<f32> = 0.0..=0.4;
/// Amplitude of the baseline wave, in font sizes.
pub(super) const WAVE_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// Random colour change of each stamp.
pub(super) const COLOR_JITTER_RANGE: RangeInclusive<f32> = 0.0..=1.0;
/// Random opacity change of each stamp, relative to the opacity.
pub(super) const OPACITY_JITTER_RANGE: RangeInclusive<f32> = 0.0..=0.5;
