use super::UnparsedFont;

/// A local font that cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum FontError {
    /// The font file is larger than accepted.
    #[error("the font has {bytes} bytes, more than the {maximum} allowed")]
    TooLarge {
        /// Size of the font.
        bytes: usize,
        /// Bound it passes.
        maximum: usize,
    },
    /// The bytes are not a TrueType or OpenType font.
    #[error("the font is not a TrueType or OpenType font")]
    Invalid(#[source] UnparsedFont),
}
