use crate::options::defaults;
use crate::{
    Appearance, Density, FontSize, InvisibleMark, Label, MarkOptions, Opacity, OptionsError,
    SecretKey,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// `MarkOptions` as written in JSON or typed on a command line, before any check.
///
/// Converting it reports why a setting is refused.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UncheckedMarkOptions {
    /// See `MarkOptions::label`.
    pub label: String,
    /// Ignored when `invisible` is false.
    pub key: String,
    /// See `MarkOptions::opacity`.
    pub opacity: f32,
    /// See `MarkOptions::density`.
    pub density: u8,
    /// See `MarkOptions::font_size`.
    pub font_size: u32,
    /// See `MarkOptions::crossed`.
    pub crossed: bool,
    /// Whether the invisible mark is asked for.
    pub invisible: bool,
    /// See `MarkOptions::appearance`.
    pub appearance: Option<Appearance>,
}

impl Default for UncheckedMarkOptions {
    fn default() -> Self {
        Self {
            label: defaults::LABEL.to_owned(),
            key: String::new(),
            opacity: defaults::OPACITY,
            density: defaults::DENSITY,
            font_size: defaults::FONT_SIZE,
            crossed: defaults::CROSSED,
            invisible: true,
            appearance: None,
        }
    }
}

impl fmt::Debug for UncheckedMarkOptions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UncheckedMarkOptions")
            .field("label", &"[redacted]")
            .field("key", &"[redacted]")
            .field("opacity", &self.opacity)
            .field("density", &self.density)
            .field("font_size", &self.font_size)
            .field("crossed", &self.crossed)
            .field("invisible", &self.invisible)
            .field("appearance", &self.appearance)
            .finish()
    }
}

impl TryFrom<UncheckedMarkOptions> for MarkOptions {
    type Error = OptionsError;

    fn try_from(unchecked: UncheckedMarkOptions) -> Result<Self, OptionsError> {
        let label = Label::new(unchecked.label)?;
        if let Some(appearance) = &unchecked.appearance {
            appearance.validate()?;
        }
        let invisible_mark = match (unchecked.invisible, unchecked.key) {
            (false, _) => InvisibleMark::Disabled,
            (true, key) if key.is_empty() => InvisibleMark::KeyMissing,
            (true, key) => InvisibleMark::Keyed(SecretKey::new(key)?),
        };
        Ok(Self {
            label,
            invisible_mark,
            opacity: Opacity::new(unchecked.opacity)?,
            density: Density::new(unchecked.density)?,
            font_size: FontSize::new(unchecked.font_size)?,
            crossed: unchecked.crossed,
            appearance: unchecked.appearance,
        })
    }
}

impl From<MarkOptions> for UncheckedMarkOptions {
    fn from(options: MarkOptions) -> Self {
        let (invisible, key) = match options.invisible_mark {
            InvisibleMark::Disabled => (false, String::new()),
            InvisibleMark::KeyMissing => (true, String::new()),
            InvisibleMark::Keyed(key) => (true, key.expose().to_owned()),
        };
        Self {
            label: options.label.as_str().to_owned(),
            key,
            opacity: options.opacity.value(),
            density: options.density.value(),
            font_size: options.font_size.value(),
            crossed: options.crossed,
            invisible,
            appearance: options.appearance,
        }
    }
}
