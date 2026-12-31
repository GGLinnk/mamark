use crate::{Appearance, Density, FontSize, Label, Opacity, OptionsError};

/// The settings that shape the visible layer, borrowed from an export or a preview.
#[derive(Clone, Copy)]
pub(crate) struct VisibleLayer<'a> {
    pub(crate) label: &'a Label,
    pub(crate) opacity: Opacity,
    pub(crate) density: Density,
    pub(crate) font_size: FontSize,
    pub(crate) crossed: bool,
    pub(crate) appearance: Option<&'a Appearance>,
}

impl VisibleLayer<'_> {
    pub(crate) fn validate(self) -> Result<(), OptionsError> {
        match self.appearance {
            Some(appearance) => appearance.validate(),
            None => Ok(()),
        }
    }
}
