use crate::{Identity, MAX_OPTIONS_BYTES, RequestError};
use mamark_core::{
    Label, MarkOptions, PreviewOptions, SecretKey, UncheckedMarkOptions, UncheckedPreviewOptions,
};
use serde::de::DeserializeOwned;

/// Refuse options longer than a request carries, for a caller that knows their length before them.
///
/// # Errors
///
/// The length passes `MAX_OPTIONS_BYTES`.
pub fn check_options_length(bytes: usize) -> Result<(), RequestError> {
    if bytes > MAX_OPTIONS_BYTES {
        return Err(RequestError::OptionsTooLarge { bytes, maximum: MAX_OPTIONS_BYTES });
    }
    Ok(())
}

/// Read bounded JSON into a request type.
///
/// # Errors
///
/// The JSON is too long or does not describe a `T`.
pub fn parse_options<T: DeserializeOwned>(json: &[u8]) -> Result<T, RequestError> {
    check_options_length(json.len())?;
    serde_json::from_slice(json).map_err(|error| RequestError::unreadable(&error))
}

/// The checked settings of an export.
///
/// # Errors
///
/// The JSON is refused or one of its values is.
pub fn mark_options(json: &[u8]) -> Result<MarkOptions, RequestError> {
    Ok(MarkOptions::try_from(parse_options::<UncheckedMarkOptions>(json)?)?)
}

/// The checked settings of a preview, which has no key.
///
/// # Errors
///
/// The JSON is refused or one of its values is.
pub fn preview_options(json: &[u8]) -> Result<PreviewOptions, RequestError> {
    Ok(PreviewOptions::try_from(parse_options::<UncheckedPreviewOptions>(json)?)?)
}

/// The checked label and secret of a verification.
///
/// # Errors
///
/// The JSON is refused, or the label or the secret is.
pub fn identity(json: &[u8]) -> Result<(Label, SecretKey), RequestError> {
    Ok(parse_options::<Identity>(json)?.check()?)
}
