/// Whether the text is a number as GitHub writes run IDs and counters, digits alone.
pub fn is_decimal(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
