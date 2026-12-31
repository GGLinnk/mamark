//! The causes an adapter reports: one number and one name each, and nothing secret in them.

use mamark_core::{CodecError, EngineError};
use mamark_request::{ApplicationErrorCode, ErrorCode, Failure, FailureCode, mark_options};
use std::collections::BTreeSet;

/// Name and number of every code of both sets.
fn declared() -> Vec<(&'static str, i32)> {
    let shared = ErrorCode::ALL.iter().map(|code| (code.name(), code.number()));
    let application = ApplicationErrorCode::ALL.iter().map(|code| (code.name(), code.number()));
    shared.chain(application).collect()
}

#[test]
fn a_number_and_a_name_stand_for_one_cause() {
    let numbers: BTreeSet<_> = declared().iter().map(|&(_, number)| number).collect();
    let names: BTreeSet<_> = declared().iter().map(|&(name, _)| name).collect();
    assert_eq!(numbers.len(), declared().len());
    assert_eq!(names.len(), declared().len());
}

#[test]
fn a_failure_names_its_cause_and_discloses_neither_the_label_nor_the_key() {
    const LABEL: &str = "SYNTHETIC CONFIDENTIAL FAILURE";
    const KEY: &str = "short-secret";
    let request = format!(r#"{{"label":"{LABEL}","key":"{KEY}"}}"#);
    let failure = mark_options(request.as_bytes()).unwrap_err().failure();
    assert_eq!(
        failure,
        Failure::new(ErrorCode::KeyTooShort, "the secret key is shorter than 24 bytes")
    );
    assert_eq!(
        serde_json::to_value(&failure).unwrap(),
        serde_json::json!({
            "code": 204,
            "name": "KeyTooShort",
            "message": "the secret key is shorter than 24 bytes",
        })
    );
    let text = format!("{failure:?}");
    assert!(!text.contains(LABEL) && !text.contains(KEY), "{text}");
}

#[test]
fn each_refusal_of_the_decoder_bounds_has_its_own_code() {
    let code = |cause| ErrorCode::from(&EngineError::Codec(cause));
    let side = CodecError::SideTooLong { width: 2, height: 1, maximum: 1 };
    let memory = CodecError::DecodingTooLarge { maximum: 1, source: None };
    let drawing = CodecError::SideNotRenderable { width: 2, height: 1, maximum: 1 };
    assert_eq!(code(side), ErrorCode::SideTooLong);
    assert_eq!(code(memory), ErrorCode::DecodingTooLarge);
    assert_eq!(code(drawing), ErrorCode::SideNotRenderable);
}
