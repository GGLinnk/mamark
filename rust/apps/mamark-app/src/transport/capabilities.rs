use super::request_encoding::RequestEncoding;
use mamark_request::TRANSPORT_VERSION;
use serde::Serialize;

/// The transport contract of the running backend.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    version: u8,
    request_encoding: RequestEncoding,
}

/// Tell the interface how to send a request, so that it never guesses from a user agent.
///
/// Android's WebView only carries JSON bodies in Tauri, so it gets Base64.
#[tauri::command]
pub fn native_transport() -> Capabilities {
    Capabilities {
        version: TRANSPORT_VERSION,
        request_encoding: if cfg!(target_os = "android") {
            RequestEncoding::Base64
        } else {
            RequestEncoding::Raw
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advertises_the_compiled_backend_not_the_client() {
        let value = serde_json::to_value(native_transport()).unwrap();
        assert_eq!(value["version"], 1);
        let expected = if cfg!(target_os = "android") { "base64" } else { "raw" };
        assert_eq!(value["requestEncoding"], expected);
    }
}
