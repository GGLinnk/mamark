use super::TransportError;
use super::base64_request::decode_base64;
use std::borrow::Cow;
use tauri::ipc::InvokeBody;

/// The bytes of a body in either encoding, of at most `maximum` bytes.
pub(super) fn request_bytes(
    body: &InvokeBody,
    maximum: usize,
) -> Result<Cow<'_, [u8]>, TransportError> {
    match body {
        InvokeBody::Raw(bytes) => {
            if bytes.len() > maximum {
                return Err(TransportError::BodyTooLarge { bytes: bytes.len(), maximum });
            }
            Ok(Cow::Borrowed(bytes))
        }
        InvokeBody::Json(value) => decode_base64(value, maximum).map(Cow::Owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::json_body;
    use serde_json::json;

    #[test]
    fn preserves_all_bytes_in_both_supported_encodings() {
        let input: Vec<_> = (0..=255).collect();
        assert_eq!(request_bytes(&json_body(&input), 256).unwrap().as_ref(), input);
        let raw = InvokeBody::Raw(input.clone());
        assert!(matches!(request_bytes(&raw, 256).unwrap(), Cow::Borrowed(_)));
        assert_eq!(request_bytes(&raw, 256).unwrap().as_ref(), input);
        assert_eq!(request_bytes(&json_body(&[]), 0).unwrap().as_ref(), b"");
    }

    #[test]
    fn rejects_ambiguous_unversioned_and_malformed_requests() {
        for value in [
            json!([1, 2, 3]),
            json!({}),
            json!("AQ=="),
            json!({"version": 2, "encoding": "base64", "data": "AQ=="}),
            json!({"version": 1, "encoding": "raw", "data": "AQ=="}),
            json!({"version": 1, "encoding": "base64", "data": "AQ==", "extra": true}),
            json!({"version": 1, "encoding": "base64", "data": [1]}),
            json!({"version": 1, "encoding": "base64", "data": "***="}),
            json!({"version": 1, "encoding": "base64", "data": "AQ"}),
        ] {
            assert!(request_bytes(&InvokeBody::Json(value), 100).is_err());
        }
    }

    #[test]
    fn checks_decoded_limit_even_when_encoded_lengths_are_equal() {
        // One, two and three bytes all occupy four Base64 characters.
        assert!(request_bytes(&json_body(&[1]), 1).is_ok());
        assert!(request_bytes(&json_body(&[1, 2]), 1).is_err());
        assert!(request_bytes(&json_body(&[1, 2, 3]), 1).is_err());
        assert!(request_bytes(&json_body(&[1, 2, 3, 4]), 1).is_err());
        assert!(request_bytes(&InvokeBody::Raw(vec![1, 2]), 1).is_err());
    }
}
