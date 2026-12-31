use super::CommandError;
use crate::args::FontArgs;
use crate::io::{InputRole, is_standard_stream, read};
use std::path::Path;

/// The bytes of the optional font file, which cannot share standard input with the image.
pub(super) fn read_font(font: &FontArgs, image: &Path) -> Result<Option<Vec<u8>>, CommandError> {
    let Some(path) = font.font.as_deref() else {
        return Ok(None);
    };
    if is_standard_stream(image) && is_standard_stream(path) {
        return Err(CommandError::BothFromStandardInput);
    }
    Ok(Some(read(path, InputRole::Font, font.max_font_bytes)?))
}
