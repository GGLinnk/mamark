//! Requests and images the unit tests share.

use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde_json::json;
use std::io::Cursor;
use tauri::ipc::InvokeBody;

/// Image request as the interface frames it.
pub fn envelope(options: &impl serde::Serialize, image: &[u8], font: &[u8]) -> Vec<u8> {
    let json = serde_json::to_vec(options).unwrap();
    let mut bytes = b"MAM1".to_vec();
    bytes.extend_from_slice(&(json.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(font.len() as u32).to_le_bytes());
    bytes.extend(json);
    bytes.extend(font);
    bytes.extend(image);
    bytes
}

/// The same bytes as Android sends them.
pub fn json_body(bytes: &[u8]) -> InvokeBody {
    InvokeBody::Json(json!({"version": 1, "encoding": "base64", "data": STANDARD.encode(bytes)}))
}

/// A 512 x 384 image large enough for an invisible mark.
pub fn synthetic_png() -> Vec<u8> {
    let image = RgbaImage::from_fn(512, 384, |x, y| {
        Rgba([((x * 7 + y) % 256) as u8, ((y * 3 + x) % 256) as u8, 160, 255])
    });
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image).write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}
