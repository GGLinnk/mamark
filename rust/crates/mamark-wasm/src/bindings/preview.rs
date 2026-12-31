use crate::error::BindingError;
use mamark_request::{optional_font, preview_options};
use wasm_bindgen::prelude::*;

/// Render a visible-only preview from the JSON of the preview settings, which have no key.
///
/// An empty font means the built-in one.
///
/// # Errors
///
/// The code, name and message of the cause.
#[wasm_bindgen]
pub fn preview_png(input: &[u8], options_json: &str, font: &[u8]) -> Result<Vec<u8>, JsValue> {
    Ok(preview(input, options_json, font)?)
}

fn preview(input: &[u8], options_json: &str, font: &[u8]) -> Result<Vec<u8>, BindingError> {
    let options = preview_options(options_json.as_bytes())?;
    mamark_core::preview_png(input, &options, optional_font(font)).map_err(BindingError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamark_request::{ErrorCode, FailureCode};

    #[test]
    fn a_refused_preview_throws_the_code_of_its_cause_with_the_decoder_detail() {
        let failure =
            |input: &[u8], options: &str| preview(input, options, &[]).unwrap_err().failure();
        let key = failure(b"", r#"{"key":"unexpected"}"#);
        assert_eq!(key.name, ErrorCode::UnreadableOptions.name());
        let text = failure(b"plain text", "{}");
        assert_eq!(text.name, ErrorCode::UnsupportedFormat.name());
        let truncated = failure(b"\x89PNG\r\n\x1a\n", "{}");
        assert_eq!(truncated.name, ErrorCode::DamagedImage.name());
        assert!(truncated.message.starts_with("the image cannot be decoded: "), "{truncated:?}");
    }
}
