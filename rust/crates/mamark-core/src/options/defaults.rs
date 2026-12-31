/// Label of a mark made without one: a mark is verified with it, so it never changes.
pub(super) const LABEL: &str = "COPIE / DESTINATAIRE / USAGE UNIQUEMENT";
pub(super) const OPACITY: f32 = 0.42;
pub(super) const DENSITY: u8 = 3;
/// Crossing stamps and diagonals are drawn unless turned off.
pub(super) const CROSSED: bool = true;
/// In source-image pixels.
pub(super) const FONT_SIZE: u32 = 32;
/// Longest edge of an exact preview, in pixels.
pub(super) const PREVIEW_EDGE: u32 = 1600;

pub(super) const SEED: u32 = 0;
pub(super) const ANGLE: f32 = -23.0;
pub(super) const ANGLE_JITTER: f32 = 4.0;
pub(super) const SPACING_JITTER: f32 = 0.08;
pub(super) const SIZE_JITTER: f32 = 0.04;
pub(super) const WAVE: f32 = 0.035;
pub(super) const COLOR_JITTER: f32 = 0.08;
pub(super) const OPACITY_JITTER: f32 = 0.05;
