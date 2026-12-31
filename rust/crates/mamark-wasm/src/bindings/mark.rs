use crate::error::BindingError;
use mamark_request::{mark_options, optional_font};
use wasm_bindgen::prelude::*;

/// Render the protected PNG from the JSON of the export settings.
///
/// An empty font means the built-in one.
///
/// # Errors
///
/// The code, name and message of the cause.
#[wasm_bindgen]
pub fn mark_png(input: &[u8], options_json: &str, font: &[u8]) -> Result<Vec<u8>, JsValue> {
    Ok(mark(input, options_json, font)?)
}

fn mark(input: &[u8], options_json: &str, font: &[u8]) -> Result<Vec<u8>, BindingError> {
    let options = mark_options(options_json.as_bytes())?;
    mamark_core::watermark_png(input, &options, optional_font(font)).map_err(BindingError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamark_request::{ErrorCode, FailureCode};

    #[test]
    fn a_refused_export_throws_the_code_of_its_cause() {
        for (options, code) in [
            ("{".to_owned(), ErrorCode::UnreadableOptions),
            (" ".repeat(16 * 1024 + 1), ErrorCode::OptionsTooLarge),
            ("{}".to_owned(), ErrorCode::MissingKey),
            (r#"{"opacity":0.9}"#.to_owned(), ErrorCode::OpacityOutOfRange),
        ] {
            let failure = mark(b"", &options, &[]).unwrap_err().failure();
            assert_eq!((failure.code, failure.name), (code.number(), code.name()));
        }
    }
}
