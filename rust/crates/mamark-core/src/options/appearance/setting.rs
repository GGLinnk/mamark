use crate::options::constants::{
    ANGLE_JITTER_RANGE, ANGLE_RANGE, COLOR_JITTER_RANGE, OPACITY_JITTER_RANGE, SIZE_JITTER_RANGE,
    SPACING_JITTER_RANGE, WAVE_RANGE,
};
use std::fmt;
use std::ops::RangeInclusive;

/// A bounded setting of the seeded appearance, named as in its JSON form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppearanceSetting {
    /// `Appearance::angle`.
    Angle,
    /// `Appearance::angle_jitter`.
    AngleJitter,
    /// `Appearance::spacing_jitter`.
    SpacingJitter,
    /// `Appearance::size_jitter`.
    SizeJitter,
    /// `Appearance::wave`.
    Wave,
    /// `Appearance::color_jitter`.
    ColorJitter,
    /// `Appearance::opacity_jitter`.
    OpacityJitter,
}

impl AppearanceSetting {
    /// Every setting, in the order they are checked.
    pub const ALL: [Self; 7] = [
        Self::Angle,
        Self::AngleJitter,
        Self::SpacingJitter,
        Self::SizeJitter,
        Self::Wave,
        Self::ColorJitter,
        Self::OpacityJitter,
    ];

    /// The values accepted for this setting.
    pub fn range(self) -> RangeInclusive<f32> {
        match self {
            Self::Angle => ANGLE_RANGE,
            Self::AngleJitter => ANGLE_JITTER_RANGE,
            Self::SpacingJitter => SPACING_JITTER_RANGE,
            Self::SizeJitter => SIZE_JITTER_RANGE,
            Self::Wave => WAVE_RANGE,
            Self::ColorJitter => COLOR_JITTER_RANGE,
            Self::OpacityJitter => OPACITY_JITTER_RANGE,
        }
    }
}

impl fmt::Display for AppearanceSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Angle => "angle",
            Self::AngleJitter => "angle_jitter",
            Self::SpacingJitter => "spacing_jitter",
            Self::SizeJitter => "size_jitter",
            Self::Wave => "wave",
            Self::ColorJitter => "color_jitter",
            Self::OpacityJitter => "opacity_jitter",
        })
    }
}
