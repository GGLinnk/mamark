use crate::{EngineError, Label, ResourceLimits, SecretKey, Verification, codec, invisible};

/// Detect a marker using the original label and secret.
///
/// Detection does not authenticate the document or establish unmodified pixels.
///
/// # Errors
///
/// The image is refused, cannot be read or cannot hold an invisible mark.
pub fn verify_image(
    input: &[u8],
    label: &Label,
    key: &SecretKey,
) -> Result<Verification, EngineError> {
    verify_image_within(&ResourceLimits::default(), input, label, key)
}

/// `verify_image` under the given resource limits.
///
/// # Errors
///
/// As `verify_image`.
pub fn verify_image_within(
    limits: &ResourceLimits,
    input: &[u8],
    label: &Label,
    key: &SecretKey,
) -> Result<Verification, EngineError> {
    let image = codec::decode(limits, input, codec::Purpose::Verification)?;
    Ok(invisible::verify(&image, label, key))
}
