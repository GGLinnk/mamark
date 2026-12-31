use mamark_core::OptionsError;
use std::{error::Error, fmt};

/// A refused setting, told without the value typed for it.
///
/// A secret typed in place of a number would otherwise come back in the message.
#[derive(Debug)]
pub struct RefusedSetting(pub OptionsError);

impl fmt::Display for RefusedSetting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            OptionsError::OpacityOutOfRange { minimum, maximum, .. } => {
                write!(formatter, "the opacity is outside {minimum} to {maximum}")
            }
            OptionsError::DensityOutOfRange { minimum, maximum, .. } => {
                write!(formatter, "the density is outside {minimum} to {maximum}")
            }
            OptionsError::FontSizeOutOfRange { minimum, maximum, .. } => {
                write!(formatter, "the font size is outside {minimum} to {maximum}")
            }
            OptionsError::AppearanceOutOfRange { setting, minimum, maximum, .. } => {
                write!(formatter, "the appearance {setting} is outside {minimum} to {maximum}")
            }
            OptionsError::PreviewEdgeOutOfRange { maximum, .. } => {
                write!(formatter, "the preview edge is outside 1 to {maximum}")
            }
            refusal @ (OptionsError::MissingKey
            | OptionsError::NoPreviewEdge
            | OptionsError::BlankLabel
            | OptionsError::LabelTooLong { .. }
            | OptionsError::KeyTooShort { .. }
            | OptionsError::KeyTooLong { .. }) => refusal.fmt(formatter),
        }
    }
}

// The wrapped error is not the source: its message states the value.
impl Error for RefusedSetting {}
