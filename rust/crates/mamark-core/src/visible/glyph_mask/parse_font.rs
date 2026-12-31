use crate::{FontError, UnparsedFont};
use ab_glyph::FontRef;

/// The outline font the bytes hold.
pub(crate) fn parse_font(bytes: &[u8]) -> Result<FontRef<'_>, FontError> {
    FontRef::try_from_slice(bytes).map_err(|unit| FontError::Invalid(UnparsedFont(unit)))
}
