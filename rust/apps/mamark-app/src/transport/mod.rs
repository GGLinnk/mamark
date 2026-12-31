//! Binary IPC: the frame of an image request, and how its bytes cross the WebView bridge.

mod base64_request;
pub(crate) mod capabilities;
mod constants;
mod error;
mod png_export;
mod request_bytes;
mod request_encoding;
mod request_frame;

pub use error::TransportError;
pub use png_export::decode_png;
pub use request_frame::{ImageRequest, decode};
