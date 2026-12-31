use super::defaults;
use super::{UncheckedMarkOptions, VisibleLayer};
use crate::{Appearance, Density, FontSize, InvisibleMark, Label, Opacity, OptionsError};
use serde::{Deserialize, Serialize};

/// Settings of an export: the visible layer and the invisible mark.
///
/// In JSON it has the fields of `UncheckedMarkOptions`, and a refused value fails the reading.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "UncheckedMarkOptions", into = "UncheckedMarkOptions")]
pub struct MarkOptions {
    /// Text printed on the image and bound into the invisible mark.
    pub label: Label,
    /// Whether to embed the invisible mark, and with which secret.
    pub invisible_mark: InvisibleMark,
    /// Opacity of the visible layer.
    pub opacity: Opacity,
    /// Density of the stamp grid.
    pub density: Density,
    /// Size of the stamped text.
    pub font_size: FontSize,
    /// Add crossing stamps and, without an `appearance`, the two diagonals.
    pub crossed: bool,
    /// Seeded layout; `None` gives the uniform one.
    /// A preview and an export with the same seed place the same stamps.
    pub appearance: Option<Appearance>,
}

impl Default for MarkOptions {
    fn default() -> Self {
        Self {
            label: Label::default(),
            invisible_mark: InvisibleMark::default(),
            opacity: Opacity::default(),
            density: Density::default(),
            font_size: FontSize::default(),
            crossed: defaults::CROSSED,
            appearance: None,
        }
    }
}

impl MarkOptions {
    /// Check what the types of the fields do not already guarantee.
    ///
    /// # Errors
    ///
    /// A setting of the appearance is outside its range, or the invisible mark has no key.
    pub fn validate(&self) -> Result<(), OptionsError> {
        if let Some(appearance) = &self.appearance {
            appearance.validate()?;
        }
        match self.invisible_mark {
            InvisibleMark::KeyMissing => Err(OptionsError::MissingKey),
            InvisibleMark::Disabled | InvisibleMark::Keyed(_) => Ok(()),
        }
    }

    pub(crate) fn visible_layer(&self) -> VisibleLayer<'_> {
        VisibleLayer {
            label: &self.label,
            opacity: self.opacity,
            density: self.density,
            font_size: self.font_size,
            crossed: self.crossed,
            appearance: self.appearance.as_ref(),
        }
    }
}
