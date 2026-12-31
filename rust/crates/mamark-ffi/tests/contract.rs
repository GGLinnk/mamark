//! Statuses and messages that callers of the C ABI version 1 receive.
// The functions are called as a foreign program calls them, which only unsafe code can do.
#![allow(unsafe_code)]

use mamark_ffi::{MamarkResult, mamark_buffer_free, mamark_mark, mamark_preview, mamark_verify};
use std::{ptr, slice};

const SOURCE: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic.png");
const IDENTITY: &str = r#"{"label":"SYNTHETIC ABI","key":"synthetic-abi-secret-0123456789"}"#;

/// Status and bytes of an answer, whose buffer is released.
fn take(mut result: MamarkResult) -> (i32, Vec<u8>) {
    let bytes = if result.buffer.data.is_null() {
        Vec::new()
    } else {
        // SAFETY: a non-null buffer of this library holds `len` readable bytes.
        unsafe { slice::from_raw_parts(result.buffer.data, result.buffer.len) }.to_vec()
    };
    // SAFETY: the struct was returned by this library and is released once.
    unsafe { mamark_buffer_free(&mut result.buffer) };
    (result.status, bytes)
}

fn mark(image: &[u8], options: &str) -> (i32, Vec<u8>) {
    // SAFETY: both slices live for the call and an empty font permits a null pointer.
    take(unsafe {
        mamark_mark(image.as_ptr(), image.len(), options.as_ptr(), options.len(), ptr::null(), 0)
    })
}

fn preview(image: &[u8], options: &str) -> (i32, Vec<u8>) {
    // SAFETY: both slices live for the call and an empty font permits a null pointer.
    take(unsafe {
        mamark_preview(image.as_ptr(), image.len(), options.as_ptr(), options.len(), ptr::null(), 0)
    })
}

fn verify(image: &[u8], identity: &str) -> (i32, Vec<u8>) {
    // SAFETY: both slices live for the call.
    take(unsafe { mamark_verify(image.as_ptr(), image.len(), identity.as_ptr(), identity.len()) })
}

fn refused(message: &str) -> (i32, Vec<u8>) {
    (1, message.as_bytes().to_vec())
}

#[test]
fn an_unreadable_request_keeps_its_message() {
    let oversized = " ".repeat(16 * 1024 + 1);
    assert_eq!(mark(SOURCE, &oversized), refused("Input exceeds size limit"));
    assert_eq!(mark(SOURCE, "{"), refused("Invalid options"));
    assert_eq!(preview(SOURCE, r#"{"key":"unexpected"}"#), refused("Invalid options"));
    assert_eq!(verify(SOURCE, r#"{"label":"ONLY"}"#), refused("Invalid options"));
    // SAFETY: the null pointer is refused before any read.
    let null = take(unsafe { mamark_mark(ptr::null(), 1, ptr::null(), 0, ptr::null(), 0) });
    assert_eq!(null, refused("Nonempty input has a null pointer"));
}

#[test]
fn a_refused_setting_keeps_its_message() {
    assert_eq!(
        preview(SOURCE, r#"{"opacity":0.9}"#),
        refused("the opacity 0.9 is outside 0.1 to 0.8")
    );
    assert_eq!(mark(SOURCE, "{}"), refused("the invisible mark needs a secret key"));
    assert_eq!(
        verify(SOURCE, r#"{"label":"SYNTHETIC ABI","key":"short"}"#),
        refused("the secret key is shorter than 24 bytes")
    );
}

#[test]
fn an_unreadable_image_keeps_its_message_and_cause() {
    assert_eq!(
        verify(b"plain text", IDENTITY),
        refused("unsupported format: only PNG, JPEG and WebP are read")
    );
    let (status, message) = preview(&SOURCE[..40], "{}");
    assert_eq!(status, 1);
    let message = String::from_utf8(message).unwrap();
    assert!(message.starts_with("the image cannot be decoded: "), "{message}");
}

#[test]
fn a_success_answers_with_the_image_or_the_report() {
    let (status, png) = mark(SOURCE, IDENTITY);
    assert_eq!(status, 0);
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let (status, report) = verify(&png, IDENTITY);
    assert_eq!(status, 0);
    let report: serde_json::Value = serde_json::from_slice(&report).unwrap();
    assert_eq!(report["detected"], true);
}
