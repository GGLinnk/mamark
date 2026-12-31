use super::TransportError;
use super::constants::MAX_FRAME_BYTES;
use super::request_bytes::request_bytes;
use mamark_core::{MAX_FONT_BYTES, MAX_INPUT_BYTES};
use mamark_request::{FRAME_MAGIC, check_options_length, parse_options};
use serde::de::DeserializeOwned;
use tauri::ipc::InvokeBody;

/// The parts of an image request.
pub struct ImageRequest<T> {
    pub options: T,
    pub image: Vec<u8>,
    pub font: Vec<u8>,
}

/// Read `MAM1 | JSON length | font length | JSON | font | image`.
///
/// # Errors
///
/// The body, one of its parts or its options are refused.
pub fn decode<T: DeserializeOwned>(body: &InvokeBody) -> Result<ImageRequest<T>, TransportError> {
    decode_frame(&request_bytes(body, MAX_FRAME_BYTES)?)
}

fn decode_frame<T: DeserializeOwned>(frame: &[u8]) -> Result<ImageRequest<T>, TransportError> {
    let short = || TransportError::HeaderTooShort { bytes: frame.len() };
    let (magic, rest) = frame.split_first_chunk().ok_or_else(short)?;
    let (options_length, rest) = rest.split_first_chunk().ok_or_else(short)?;
    let (font_length, parts) = rest.split_first_chunk().ok_or_else(short)?;
    if magic != FRAME_MAGIC {
        return Err(TransportError::Magic);
    }
    let options_length = u32::from_le_bytes(*options_length) as usize;
    let font_length = u32::from_le_bytes(*font_length) as usize;
    check_options_length(options_length)?;
    if font_length > MAX_FONT_BYTES {
        return Err(TransportError::FontTooLarge { bytes: font_length, maximum: MAX_FONT_BYTES });
    }
    let truncated = || TransportError::Truncated { bytes: frame.len() };
    let (options, parts) = parts.split_at_checked(options_length).ok_or_else(truncated)?;
    let (font, image) = parts.split_at_checked(font_length).ok_or_else(truncated)?;
    if image.len() > MAX_INPUT_BYTES {
        return Err(TransportError::ImageTooLarge { bytes: image.len(), maximum: MAX_INPUT_BYTES });
    }
    let options = parse_options(options)?;
    Ok(ImageRequest { options, font: font.to_vec(), image: image.to_vec() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{envelope, json_body, synthetic_png};
    use mamark_core::{PreviewOptions, preview_png};
    use mamark_request::{ApplicationErrorCode, ErrorCode, FailureCode};
    use serde_json::{Value, json};

    #[test]
    fn rejects_truncated_and_oversized_envelopes() {
        assert!(decode_frame::<Value>(b"MAM1").is_err());
        let mut value = b"MAM1".to_vec();
        value.extend_from_slice(&u32::MAX.to_le_bytes());
        value.extend_from_slice(&0_u32.to_le_bytes());
        assert!(decode_frame::<Value>(&value).is_err());
        assert!(decode::<Value>(&json_body(&value)).is_err());
    }

    #[test]
    fn both_transports_preserve_image_font_and_unicode_options() {
        let bytes = envelope(&json!({"label":"COPIE ÉTÉ / 日本語"}), &[137, 80, 78, 71], &[7]);
        for body in [InvokeBody::Raw(bytes.clone()), json_body(&bytes)] {
            let decoded = decode::<Value>(&body).unwrap();
            assert_eq!(decoded.font, [7]);
            assert_eq!(decoded.image, [137, 80, 78, 71]);
            assert_eq!(decoded.options["label"], "COPIE ÉTÉ / 日本語");
        }
    }

    #[test]
    fn both_transports_give_the_engine_the_same_request() {
        let input = synthetic_png();
        let request = envelope(&json!({"label": "COPIE / TEST ANDROID"}), &input, &[]);
        let preview = |body: InvokeBody| {
            let decoded = decode::<PreviewOptions>(&body).unwrap();
            preview_png(&decoded.image, &decoded.options, None).unwrap()
        };
        assert_eq!(preview(InvokeBody::Raw(request.clone())), preview(json_body(&request)));
    }

    #[test]
    fn a_short_request_and_a_foreign_one_are_told_apart() {
        let refused = |frame: &[u8]| decode_frame::<Value>(frame).err().unwrap();
        let short = refused(b"MAM1");
        let foreign = refused(&[0; mamark_request::FRAME_HEADER_BYTES]);
        assert_ne!(short.to_string(), foreign.to_string());
        assert_ne!(short.diagnosis(), foreign.diagnosis());
        assert_eq!(short.failure().name, ApplicationErrorCode::RequestHeader.name());
        assert_eq!(foreign.failure().name, ApplicationErrorCode::RequestHeader.name());
    }

    #[test]
    fn a_preview_request_refuses_a_key() {
        let request =
            envelope(&json!({"label": "TEST", "key": "must-not-enter-preview"}), &[], &[]);
        assert!(decode::<PreviewOptions>(&json_body(&request)).is_err());
    }

    #[test]
    fn options_are_refused_as_the_other_adapters_refuse_them() {
        let frame = |options: &[u8], announced: u32| {
            let mut frame = b"MAM1".to_vec();
            frame.extend_from_slice(&announced.to_le_bytes());
            frame.extend_from_slice(&0_u32.to_le_bytes());
            frame.extend_from_slice(options);
            InvokeBody::Raw(frame)
        };
        let refused = |body: InvokeBody| decode::<Value>(&body).err().unwrap().failure();
        let shared = |json: &[u8]| mamark_request::mark_options(json).unwrap_err().failure();
        let damaged: &[u8] = br#"{"label":"SYNTHETIC""#;
        assert_eq!(refused(frame(damaged, damaged.len() as u32)), shared(damaged));
        let long = vec![b' '; mamark_request::MAX_OPTIONS_BYTES + 1];
        assert_eq!(refused(frame(&[], long.len() as u32)), shared(&long));
    }

    #[test]
    fn each_refusal_of_the_transport_has_its_own_cause() {
        let cause = |body: InvokeBody| decode::<Value>(&body).err().unwrap().failure().code;
        let json_cause = |value: Value| cause(InvokeBody::Json(value));
        let header = |font: u32, options: u32| {
            let mut frame = b"MAM1".to_vec();
            frame.extend_from_slice(&options.to_le_bytes());
            frame.extend_from_slice(&font.to_le_bytes());
            frame
        };
        let mut unreadable = header(0, 1);
        unreadable.push(b'{');
        for (found, expected) in [
            (
                cause(InvokeBody::Raw(b"MAM1".to_vec())),
                ApplicationErrorCode::RequestHeader.number(),
            ),
            (cause(InvokeBody::Raw(header(0, u32::MAX))), ErrorCode::OptionsTooLarge.number()),
            (cause(InvokeBody::Raw(header(u32::MAX, 0))), ErrorCode::FontTooLarge.number()),
            (cause(InvokeBody::Raw(header(0, 1))), ApplicationErrorCode::TruncatedRequest.number()),
            (cause(InvokeBody::Raw(unreadable)), ErrorCode::UnreadableOptions.number()),
            (json_cause(json!({})), ApplicationErrorCode::UnreadableEnvelope.number()),
            (
                json_cause(json!({"version": 2, "encoding": "base64", "data": ""})),
                ApplicationErrorCode::UnsupportedTransferVersion.number(),
            ),
            (
                json_cause(json!({"version": 1, "encoding": "base64", "data": "***="})),
                ApplicationErrorCode::UnreadableEncoding.number(),
            ),
        ] {
            assert_eq!(found, expected);
        }
    }
}
