use super::TransportError;
use super::constants::PNG_SIGNATURE;
use super::request_bytes::request_bytes;
use mamark_core::MAX_INPUT_BYTES;
use tauri::ipc::InvokeBody;

/// The PNG of an export request, which carries nothing else.
///
/// # Errors
///
/// The body is refused or does not start as a PNG.
pub fn decode_png(body: &InvokeBody) -> Result<Vec<u8>, TransportError> {
    let bytes = request_bytes(body, MAX_INPUT_BYTES)?;
    if !bytes.starts_with(PNG_SIGNATURE) {
        return Err(TransportError::NotPng);
    }
    Ok(bytes.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{json_body, synthetic_png};

    #[test]
    fn a_png_crosses_both_transports_unchanged_and_anything_else_is_refused() {
        let png = synthetic_png();
        assert_eq!(decode_png(&json_body(&png)).unwrap(), png);
        assert_eq!(decode_png(&InvokeBody::Raw(png.clone())).unwrap(), png);
        for body in [json_body(b"not a PNG"), InvokeBody::Raw(vec![])] {
            assert_eq!(decode_png(&body).unwrap_err().to_string(), "Invalid PNG export");
        }
    }
}
