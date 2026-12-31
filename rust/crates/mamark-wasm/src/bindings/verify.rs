use crate::error::BindingError;
use mamark_request::Identity;
use wasm_bindgen::prelude::*;

/// Verify an image against a label and a key, and answer the report as JSON.
///
/// The report says whether the mark is detected, not whether the document is authentic.
///
/// # Errors
///
/// The code, name and message of the cause.
#[wasm_bindgen]
pub fn verify_mark(input: &[u8], label: &str, key: &str) -> Result<String, JsValue> {
    let identity = Identity { label: label.to_owned(), key: key.to_owned() };
    Ok(verify(input, identity)?)
}

fn verify(input: &[u8], identity: Identity) -> Result<String, BindingError> {
    let (label, key) = identity.check()?;
    let report = mamark_core::verify_image(input, &label, &key)?;
    serde_json::to_string(&report).map_err(BindingError::UnwritableResult)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamark_request::{ErrorCode, FailureCode};

    #[test]
    fn a_refused_verification_throws_the_code_of_its_cause_without_the_identity() {
        let identity = Identity { label: "SYNTHETIC".into(), key: "short".into() };
        let failure = verify(b"", identity).unwrap_err().failure();
        assert_eq!(failure.name, ErrorCode::KeyTooShort.name());
        assert!(!failure.message.contains("SYNTHETIC"), "{failure:?}");
    }
}
