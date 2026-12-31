use super::TransportError;
use super::constants::{BASE64_GROUP_BYTES, BASE64_GROUP_CHARACTERS};
use base64::{Engine, engine::general_purpose::STANDARD};
use mamark_request::TRANSPORT_VERSION;
use serde::Deserialize;
use serde_json::Value;

/// JSON body that carries the bytes of a request as text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Base64Request<'a> {
    version: u8,
    encoding: Encoding,
    #[serde(borrow)]
    data: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Encoding {
    Base64,
}

/// Decode the bytes, bounding both the text and what it decodes to.
pub(super) fn decode_base64(value: &Value, maximum: usize) -> Result<Vec<u8>, TransportError> {
    // The text is borrowed, never copied to check the shape of the body.
    // The parser's message could quote the body, so only its kind is kept.
    let request = Base64Request::deserialize(value)
        .map_err(|error| TransportError::Envelope { category: error.classify() })?;
    if request.version != TRANSPORT_VERSION {
        return Err(TransportError::Version { version: request.version });
    }
    let Encoding::Base64 = request.encoding;
    let longest_text = maximum
        .div_ceil(BASE64_GROUP_BYTES)
        .checked_mul(BASE64_GROUP_CHARACTERS)
        .ok_or(TransportError::LimitOverflow)?;
    if request.data.len() > longest_text {
        return Err(TransportError::EncodedTooLarge {
            characters: request.data.len(),
            maximum: longest_text,
        });
    }
    let bytes = STANDARD.decode(request.data).map_err(TransportError::Encoding)?;
    if bytes.len() > maximum {
        return Err(TransportError::DecodedTooLarge { bytes: bytes.len(), maximum });
    }
    Ok(bytes)
}
