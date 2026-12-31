use crate::FontError;

pub(crate) fn check_font_size(font: &[u8], max_bytes: usize) -> Result<(), FontError> {
    if font.len() > max_bytes {
        return Err(FontError::TooLarge { bytes: font.len(), maximum: max_bytes });
    }
    Ok(())
}
