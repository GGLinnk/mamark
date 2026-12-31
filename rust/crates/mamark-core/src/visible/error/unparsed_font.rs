/// Why the bytes of a font are refused, said in words.
///
/// The error of the parser is a unit value whose only text is its type name.
#[derive(Debug, thiserror::Error)]
#[error("its bytes cannot be parsed as a font")]
pub struct UnparsedFont(pub ab_glyph::InvalidFont);
