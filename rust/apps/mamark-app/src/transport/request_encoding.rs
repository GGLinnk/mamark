use serde::Serialize;

/// Encoding the interface uses for the body of an image request.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum RequestEncoding {
    Raw,
    Base64,
}
