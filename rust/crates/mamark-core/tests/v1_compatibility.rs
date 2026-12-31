//! A mark written with the v1 encoding stays readable.
//!
//! The fixtures are synthetic images marked by the v1 engine.
//! Their coloured blocks give large coefficients, sensitive to the step and the luminance weights.
//! They are never regenerated: a new file would follow the engine under test.

use mamark_core::{Label, MarkOptions, SecretKey, Verification, verify_image};

/// Label of a mark made without one: it is part of what such a mark is verified with.
const DEFAULT_LABEL: &str = "COPIE / DESTINATAIRE / USAGE UNIQUEMENT";

struct Fixture {
    png: &'static [u8],
    label: &'static str,
    key: &'static str,
    /// Two frequency carriers per complete 8x8 block.
    carriers: usize,
}

/// 256 x 192 pixels: exactly the smallest block count that takes an invisible mark.
const DEFAULT_LABEL_MARK: Fixture = Fixture {
    png: include_bytes!("fixtures/v1_default_label.png"),
    label: DEFAULT_LABEL,
    key: "synthetic-v1-fixture-secret-0123456789",
    carriers: 1536,
};

/// 269 x 203 pixels, leaving partial blocks on two edges.
/// Label and key carry outer spaces and non-ASCII text, both signed byte for byte.
const UNICODE_LABEL_MARK: Fixture = Fixture {
    png: include_bytes!("fixtures/v1_unicode_label.png"),
    label: "  COPIE ÉTÉ / 日本語 / FIXTURE  ",
    key: "  clé synthétique v1 de la fixture  ",
    carriers: 1650,
};

fn read(png: &[u8], label: &str, key: &str) -> Verification {
    let label = Label::new(label).unwrap();
    let key = SecretKey::new(key).unwrap();
    verify_image(png, &label, &key).unwrap()
}

#[test]
fn the_default_label_is_unchanged() {
    assert_eq!(MarkOptions::default().label.as_str(), DEFAULT_LABEL);
}

#[test]
fn a_v1_mark_is_read_back_exactly() {
    for fixture in [DEFAULT_LABEL_MARK, UNICODE_LABEL_MARK] {
        let report = read(fixture.png, fixture.label, fixture.key);
        assert!(report.detected, "{report:?}");
        assert_eq!(report.total_bits, 128);
        assert_eq!(report.matching_bits, 128);
        assert_eq!(report.carriers, fixture.carriers);
        assert_eq!(report.matching_carriers, 1.0);
    }
}

#[test]
fn a_v1_mark_refuses_any_other_identity() {
    for fixture in [DEFAULT_LABEL_MARK, UNICODE_LABEL_MARK] {
        let other_key = "another-synthetic-secret-0123456789";
        assert!(!read(fixture.png, fixture.label, other_key).detected);
        let other_label = format!("{}.", fixture.label);
        assert!(!read(fixture.png, &other_label, fixture.key).detected);
    }
    let Fixture { png, label, key, .. } = UNICODE_LABEL_MARK;
    assert!(!read(png, label.trim(), key).detected);
    assert!(!read(png, label, key.trim()).detected);
}
