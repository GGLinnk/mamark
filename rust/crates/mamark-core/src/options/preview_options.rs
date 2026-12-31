use super::{UncheckedPreviewOptions, VisibleLayer};
use crate::{Appearance, Density, FontSize, Label, MarkOptions, MaximumEdge, Opacity};
use serde::{Deserialize, Serialize};

/// Settings of a preview, which has no secret.
///
/// An exact preview is rendered at source resolution, then reduced to `max_edge`.
/// In JSON it has the fields of `UncheckedPreviewOptions`, and a refused value fails the reading.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(try_from = "UncheckedPreviewOptions", into = "UncheckedPreviewOptions")]
pub struct PreviewOptions {
    /// See `MarkOptions::label`.
    pub label: Label,
    /// See `MarkOptions::opacity`.
    pub opacity: Opacity,
    /// See `MarkOptions::density`.
    pub density: Density,
    /// See `MarkOptions::font_size`.
    pub font_size: FontSize,
    /// See `MarkOptions::crossed`.
    pub crossed: bool,
    /// Longest edge of the returned preview.
    pub max_edge: MaximumEdge,
    /// See `MarkOptions::appearance`.
    pub appearance: Option<Appearance>,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self::from(&MarkOptions::default())
    }
}

impl From<&MarkOptions> for PreviewOptions {
    fn from(options: &MarkOptions) -> Self {
        Self {
            label: options.label.clone(),
            opacity: options.opacity,
            density: options.density,
            font_size: options.font_size,
            crossed: options.crossed,
            max_edge: MaximumEdge::default(),
            appearance: options.appearance.clone(),
        }
    }
}

impl PreviewOptions {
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
