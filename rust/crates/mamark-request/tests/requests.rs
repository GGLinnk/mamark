//! What a decoded request yields, and how each refusal is numbered without disclosing it.

use mamark_core::{InvisibleMark, OptionsError, verify_image};
use mamark_request::{
    ErrorCode, MAX_OPTIONS_BYTES, RequestError, identity, mark_options, optional_font,
    preview_options,
};

const LABEL: &str = "SYNTHETIC CONFIDENTIAL REQUEST";
const KEY: &str = "synthetic-request-secret-0123456789";

fn json(value: serde_json::Value) -> Vec<u8> {
    serde_json::to_vec(&value).unwrap()
}

#[test]
fn a_request_decodes_into_checked_settings() {
    let options = mark_options(&json(serde_json::json!({"label": LABEL, "key": KEY}))).unwrap();
    assert_eq!(options.label.as_str(), LABEL);
    assert!(matches!(options.invisible_mark, InvisibleMark::Keyed(_)));
    let preview = preview_options(b"{}").unwrap();
    assert_eq!(preview.max_edge.value(), 1600);
    let (label, key) = identity(&json(serde_json::json!({"label": LABEL, "key": KEY}))).unwrap();
    assert!(verify_image(b"not an image", &label, &key).is_err());
}

#[test]
fn an_empty_font_is_no_font() {
    assert_eq!(optional_font(&[]), None);
    assert_eq!(optional_font(&[1]), Some(&[1_u8][..]));
}

#[test]
fn each_refusal_carries_its_own_number() {
    let oversized = vec![b' '; MAX_OPTIONS_BYTES + 1];
    let error = mark_options(&oversized).unwrap_err();
    assert_eq!(error.code(), ErrorCode::OptionsTooLarge);
    for (request, code) in [
        (&b"{"[..], ErrorCode::UnreadableOptions),
        (br#"{"key":"unexpected"}"#, ErrorCode::UnreadableOptions),
        (br#"{"label":" "}"#, ErrorCode::BlankLabel),
        (br#"{"opacity":0.9}"#, ErrorCode::OpacityOutOfRange),
        (br#"{"max_edge":0}"#, ErrorCode::NoPreviewEdge),
    ] {
        assert_eq!(preview_options(request).unwrap_err().code(), code);
    }
    assert!(matches!(
        identity(br#"{"label":"A","key":"short"}"#),
        Err(RequestError::Refused(OptionsError::KeyTooShort { .. }))
    ));
}

#[test]
fn options_that_are_not_json_are_told_apart_from_options_of_another_shape() {
    let refused = |json: &[u8]| preview_options(json).unwrap_err();
    for (request, words) in [
        (&b"{"[..], "not valid JSON"),
        (b"{}}", "not valid JSON"),
        (br#"{"key":"unexpected"}"#, "do not describe the request"),
        (b"7", "do not describe the request"),
    ] {
        let error = refused(request);
        assert!(error.to_string().contains(words), "{error}");
        assert_eq!(error.code(), ErrorCode::UnreadableOptions);
    }
}

#[test]
fn published_numbers_are_unique_and_ordered() {
    let numbers: Vec<i32> = ErrorCode::ALL.iter().map(|&code| code as i32).collect();
    assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]), "{numbers:?}");
    assert!(numbers[0] > 0, "0 stands for success");
}

#[test]
fn an_unreadable_request_never_repeats_what_it_read() {
    // Each value sits where another type is expected, so the parser would quote it.
    for request in [
        json(serde_json::json!({"opacity": KEY})),
        json(serde_json::json!({"crossed": LABEL})),
        json(serde_json::json!({KEY: true})),
    ] {
        let error = mark_options(&request).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(!text.contains(KEY) && !text.contains(LABEL), "{text}");
    }
    let decoded = serde_json::from_value::<mamark_request::Identity>(
        serde_json::json!({"label": LABEL, "key": KEY}),
    )
    .unwrap();
    let debug = format!("{decoded:?}");
    assert!(!debug.contains(KEY) && !debug.contains(LABEL));
}
