//! Contract of the WebAssembly functions on accepted requests, run natively.
//!
//! A refused request builds a JavaScript value, which only exists on the WebAssembly target.

use mamark_core::{InvisibleMark, Label, MarkOptions, MaximumEdge, PreviewOptions, SecretKey};
use mamark_wasm::{mark_png, preview_png, verify_mark};

const SOURCE: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic.png");
const LABEL: &str = "SYNTHETIC WASM COPY";
const KEY: &str = "synthetic-wasm-test-secret-0123456789";

fn options() -> MarkOptions {
    MarkOptions {
        label: Label::new(LABEL).unwrap(),
        invisible_mark: InvisibleMark::Keyed(SecretKey::new(KEY).unwrap()),
        ..Default::default()
    }
}

#[test]
fn mark_png_applies_the_engine_to_the_json_options() {
    let json = serde_json::to_string(&options()).unwrap();
    let expected = mamark_core::watermark_png(SOURCE, &options(), None).unwrap();
    assert_eq!(mark_png(SOURCE, &json, &[]).unwrap(), expected);
}

#[test]
fn preview_png_applies_the_engine_to_the_json_options() {
    let preview = PreviewOptions {
        max_edge: MaximumEdge::new(100).unwrap(),
        ..PreviewOptions::from(&options())
    };
    let json = serde_json::to_string(&preview).unwrap();
    let expected = mamark_core::preview_png(SOURCE, &preview, None).unwrap();
    assert_eq!(preview_png(SOURCE, &json, &[]).unwrap(), expected);
}

#[test]
fn verify_mark_answers_with_the_report_as_json() {
    let marked = mamark_core::watermark_png(SOURCE, &options(), None).unwrap();
    let report: serde_json::Value =
        serde_json::from_str(&verify_mark(&marked, LABEL, KEY).unwrap()).unwrap();
    assert_eq!(report["detected"], true);
    for field in ["matching_bits", "total_bits", "matching_carriers", "carriers"] {
        assert!(report[field].is_number(), "{field}");
    }
}
