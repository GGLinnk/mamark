use crate::options::defaults;
use crate::{AppearanceSetting, OptionsError};
use serde::{Deserialize, Serialize};

/// Seeded variation of the visible layer: the same seed gives the same layout.
///
/// The seed is public, not a cryptographic key.
/// Every other number has a range, which `AppearanceSetting::range` gives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    /// Selects one of the layouts the other settings allow.
    pub seed: u32,
    /// Rotation of the stamps, in degrees.
    pub angle: f32,
    /// Largest random rotation added to a stamp, in degrees.
    pub angle_jitter: f32,
    /// Random shift of a stamp: at most half this share of the grid stride each way.
    pub spacing_jitter: f32,
    /// Largest random size change of a stamp, as a share of its size.
    pub size_jitter: f32,
    /// Amplitude of the baseline wave, in font sizes.
    pub wave: f32,
    /// Share of the renderer's largest random change of a colour channel.
    pub color_jitter: f32,
    /// Largest random opacity change, as a share of the opacity.
    pub opacity_jitter: f32,
    /// Draw some stamps bolder.
    pub vary_weight: bool,
    /// Shear each stamp by its own amount.
    pub vary_slant: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            seed: defaults::SEED,
            angle: defaults::ANGLE,
            angle_jitter: defaults::ANGLE_JITTER,
            spacing_jitter: defaults::SPACING_JITTER,
            size_jitter: defaults::SIZE_JITTER,
            wave: defaults::WAVE,
            color_jitter: defaults::COLOR_JITTER,
            opacity_jitter: defaults::OPACITY_JITTER,
            vary_weight: false,
            vary_slant: false,
        }
    }
}

impl Appearance {
    /// The number of one setting.
    pub fn value(&self, setting: AppearanceSetting) -> f32 {
        match setting {
            AppearanceSetting::Angle => self.angle,
            AppearanceSetting::AngleJitter => self.angle_jitter,
            AppearanceSetting::SpacingJitter => self.spacing_jitter,
            AppearanceSetting::SizeJitter => self.size_jitter,
            AppearanceSetting::Wave => self.wave,
            AppearanceSetting::ColorJitter => self.color_jitter,
            AppearanceSetting::OpacityJitter => self.opacity_jitter,
        }
    }

    /// Check every setting against its range.
    ///
    /// # Errors
    ///
    /// The first setting that is not a number of its range.
    pub fn validate(&self) -> Result<(), OptionsError> {
        for setting in AppearanceSetting::ALL {
            let value = self.value(setting);
            let range = setting.range();
            if !value.is_finite() || !range.contains(&value) {
                let (minimum, maximum) = range.into_inner();
                return Err(OptionsError::AppearanceOutOfRange {
                    setting,
                    value,
                    minimum,
                    maximum,
                });
            }
        }
        Ok(())
    }
}
