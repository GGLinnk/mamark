use crate::AppearanceSetting;

/// A setting refused before any image is read.
#[derive(Debug, thiserror::Error)]
pub enum OptionsError {
    /// The invisible mark is asked for without a secret.
    #[error("the invisible mark needs a secret key")]
    MissingKey,
    /// The longest edge of a preview is zero.
    #[error("the preview edge is zero")]
    NoPreviewEdge,
    /// The label holds no visible character.
    #[error("the label is blank")]
    BlankLabel,
    /// The label is longer than a mark accepts.
    #[error("the label has {characters} characters, more than the {maximum} allowed")]
    LabelTooLong {
        /// Length of the label.
        characters: usize,
        /// Longest accepted label.
        maximum: usize,
    },
    /// The secret key is too weak for the invisible mark.
    #[error("the secret key is shorter than {minimum} bytes")]
    KeyTooShort {
        /// Shortest accepted key, in bytes.
        minimum: usize,
    },
    /// The secret key is longer than accepted.
    #[error("the secret key is longer than {maximum} bytes")]
    KeyTooLong {
        /// Longest accepted key, in bytes.
        maximum: usize,
    },
    /// The opacity is outside its range.
    #[error("the opacity {value} is outside {minimum} to {maximum}")]
    OpacityOutOfRange {
        /// Refused opacity.
        value: f32,
        /// Lowest accepted opacity.
        minimum: f32,
        /// Highest accepted opacity.
        maximum: f32,
    },
    /// The density is outside its range.
    #[error("the density {value} is outside {minimum} to {maximum}")]
    DensityOutOfRange {
        /// Refused level.
        value: u8,
        /// Lowest accepted level.
        minimum: u8,
        /// Highest accepted level.
        maximum: u8,
    },
    /// The font size is outside its range.
    #[error("the font size {value} is outside {minimum} to {maximum}")]
    FontSizeOutOfRange {
        /// Refused size.
        value: u32,
        /// Smallest accepted size.
        minimum: u32,
        /// Largest accepted size.
        maximum: u32,
    },
    /// One setting of the seeded appearance is outside its range.
    #[error("the appearance {setting} {value} is outside {minimum} to {maximum}")]
    AppearanceOutOfRange {
        /// Setting that is refused.
        setting: AppearanceSetting,
        /// Refused number.
        value: f32,
        /// Lowest accepted number.
        minimum: f32,
        /// Highest accepted number.
        maximum: f32,
    },
    /// The longest edge asked of an exact preview is outside its range.
    #[error("the preview edge {value} is outside 1 to {maximum}")]
    PreviewEdgeOutOfRange {
        /// Refused edge.
        value: u32,
        /// Longest accepted edge.
        maximum: u32,
    },
}
