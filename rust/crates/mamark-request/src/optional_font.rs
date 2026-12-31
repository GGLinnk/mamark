/// The font of a request, where no byte stands for the built-in font.
pub fn optional_font(bytes: &[u8]) -> Option<&[u8]> {
    (!bytes.is_empty()).then_some(bytes)
}
