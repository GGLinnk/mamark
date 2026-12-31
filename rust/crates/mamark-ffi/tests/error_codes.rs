//! The number of each cause, as the function returns it and as the header declares it.
// The functions are called as a foreign program calls them, which only unsafe code can do.
#![allow(unsafe_code)]

use mamark_ffi::{
    MamarkResult, mamark_buffer_free, mamark_last_error_code, mamark_mark, mamark_preview,
    mamark_verify,
};
use mamark_request::ErrorCode;
use std::ptr;

const SOURCE: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic.png");
const HEADER: &str = include_str!("../include/mamark.h");

/// Release the buffer of an answer and read the code its call left.
fn code_of(mut result: MamarkResult) -> i32 {
    // SAFETY: the struct was returned by this library and is released once.
    unsafe { mamark_buffer_free(&mut result.buffer) };
    mamark_last_error_code()
}

fn mark(image: &[u8], options: &str, font: &[u8]) -> i32 {
    // SAFETY: the three slices live for the call.
    code_of(unsafe {
        mamark_mark(
            image.as_ptr(),
            image.len(),
            options.as_ptr(),
            options.len(),
            font.as_ptr(),
            font.len(),
        )
    })
}

fn preview(image: &[u8], options: &str) -> i32 {
    // SAFETY: both slices live for the call and an empty font permits a null pointer.
    code_of(unsafe {
        mamark_preview(image.as_ptr(), image.len(), options.as_ptr(), options.len(), ptr::null(), 0)
    })
}

#[test]
fn each_refusal_leaves_the_number_of_its_cause() {
    let identity = r#"{"label":"SYNTHETIC ABI","key":"synthetic-abi-secret-0123456789"}"#;
    let oversized = " ".repeat(16 * 1024 + 1);
    for (code, expected) in [
        (mark(SOURCE, "{", b""), ErrorCode::UnreadableOptions),
        (mark(SOURCE, &oversized, b""), ErrorCode::OptionsTooLarge),
        (mark(SOURCE, "{}", b""), ErrorCode::MissingKey),
        (mark(SOURCE, identity, b"not a font"), ErrorCode::InvalidFont),
        (mark(b"plain text", identity, b""), ErrorCode::UnsupportedFormat),
        (preview(SOURCE, r#"{"opacity":0.9}"#), ErrorCode::OpacityOutOfRange),
        (preview(SOURCE, r#"{"max_edge":4097}"#), ErrorCode::PreviewEdgeOutOfRange),
        (preview(&SOURCE[..40], "{}"), ErrorCode::DamagedImage),
    ] {
        assert_eq!(code, expected as i32, "{expected:?}");
    }
    // SAFETY: the null pointer is refused before any read.
    let null = unsafe { mamark_verify(ptr::null(), 1, ptr::null(), 0) };
    assert_eq!(code_of(null), ErrorCode::NullInput as i32);
}

#[test]
fn a_success_clears_the_number_of_the_calling_thread_only() {
    assert_eq!(mamark_last_error_code(), 0);
    assert_ne!(preview(b"plain text", "{}"), 0);
    std::thread::spawn(|| assert_eq!(mamark_last_error_code(), 0)).join().unwrap();
    assert_ne!(mamark_last_error_code(), 0);
    assert_eq!(preview(SOURCE, "{}"), 0);
}

/// `BlankLabel` as the header spells it: `MAMARK_ERROR_BLANK_LABEL`.
fn header_name(code: ErrorCode) -> String {
    let mut name = "MAMARK_ERROR".to_owned();
    for character in format!("{code:?}").chars() {
        if character.is_ascii_uppercase() {
            name.push('_');
        }
        name.push(character.to_ascii_uppercase());
    }
    name
}

#[test]
fn the_header_declares_exactly_the_numbers_of_the_library() {
    let declared: Vec<(String, i32)> = HEADER
        .lines()
        .filter_map(|line| line.trim().trim_end_matches(',').split_once(" = "))
        .filter(|(name, _)| name.starts_with("MAMARK_ERROR_"))
        .map(|(name, number)| (name.to_owned(), number.parse().unwrap()))
        .collect();
    let mut expected = vec![("MAMARK_ERROR_NONE".to_owned(), 0)];
    expected.extend(ErrorCode::ALL.iter().map(|&code| (header_name(code), code as i32)));
    assert_eq!(declared, expected);
}
