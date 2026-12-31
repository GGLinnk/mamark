use crate::options::defaults;
use crate::{
    Appearance, Density, FontSize, Label, MaximumEdge, Opacity, OptionsError, PreviewOptions,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// `PreviewOptions` as written in JSON or typed on a command line, before any check.
///
/// It has no key: a preview refuses one as an unknown field.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UncheckedPreviewOptions {
    /// See `PreviewOptions::label`.
    pub label: String,
    /// See `PreviewOptions::opacity`.
    pub opacity: f32,
    /// See `PreviewOptions::density`.
    pub density: u8,
    /// See `PreviewOptions::font_size`.
    pub font_size: u32,
    /// See `PreviewOptions::crossed`.
    pub crossed: bool,
    /// See `PreviewOptions::max_edge`.
    pub max_edge: u32,
    /// See `PreviewOptions::appearance`.
    pub appearance: Option<Appearance>,
}

impl Default for UncheckedPreviewOptions {
    fn default() -> Self {
        Self {
            label: defaults::LABEL.to_owned(),
            opacity: defaults::OPACITY,
            density: defaults::DENSITY,
            font_size: defaults::FONT_SIZE,
            crossed: defaults::CROSSED,
            max_edge: defaults::PREVIEW_EDGE,
            appearance: None,
        }
    }
}

impl fmt::Debug for UncheckedPreviewOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UncheckedPreviewOptions")
            .field("label", &"[redacted]")
            .field("opacity", &self.opacity)
            .field("density", &self.density)
            .field("font_size", &self.font_size)
            .field("crossed", &self.crossed)
            .field("max_edge", &self.max_edge)
            .field("appearance", &self.appearance)
            .finish()
    }
}

impl TryFrom<UncheckedPreviewOptions> for PreviewOptions {
    type Error = OptionsError;

    fn try_from(unchecked: UncheckedPreviewOptions) -> Result<Self, OptionsError> {
        let max_edge = MaximumEdge::new(unchecked.max_edge)?;
        let label = Label::new(unchecked.label)?;
        if let Some(appearance) = &unchecked.appearance {
            appearance.validate()?;
        }
        Ok(Self {
            label,
            opacity: Opacity::new(unchecked.opacity)?,
            density: Density::new(unchecked.density)?,
            font_size: FontSize::new(unchecked.font_size)?,
            crossed: unchecked.crossed,
            max_edge,
            appearance: unchecked.appearance,
        })
    }
}

impl From<PreviewOptions> for UncheckedPreviewOptions {
    fn from(options: PreviewOptions) -> Self {
        Self {
            label: options.label.as_str().to_owned(),
            opacity: options.opacity.value(),
            density: options.density.value(),
            font_size: options.font_size.value(),
            crossed: options.crossed,
            max_edge: options.max_edge.value(),
            appearance: options.appearance,
        }
    }
}
