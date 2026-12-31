use crate::support::{KEY, decoded, key, keyed, label, png, visible_only};
use mamark_core::{
    CodecError, EngineError, InvisibleMark, MarkOptions, OptionsError, verify_image, watermark_png,
};

fn sample(width: u32, height: u32, alpha: u8) -> Vec<u8> {
    png(width, height, |x, y| {
        [((x * 9 + y) % 220 + 15) as u8, ((y * 3) % 180 + 30) as u8, 165, alpha]
    })
}

fn options() -> MarkOptions {
    keyed("COPIE / TEST SYNTHETIQUE / DESTINATAIRE A")
}

#[test]
fn round_trip_rejects_wrong_key_label_and_unmarked_input() {
    let original = sample(512, 384, 255);
    let snapshot = original.clone();
    let options = options();
    let marked = watermark_png(&original, &options, None).unwrap();
    assert!(marked.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_eq!(original, snapshot);
    let detected = |image: &[u8], text: &str, secret: &str| {
        verify_image(image, &label(text), &key(secret)).unwrap().detected
    };
    let text = options.label.as_str();
    assert!(detected(&marked, text, KEY));
    assert!(!detected(&marked, text, "another-valid-secret-0123456789"));
    assert!(!detected(&marked, "ANOTHER RECIPIENT", KEY));
    assert!(!detected(&original, text, KEY));
}

#[test]
fn visible_only_accepts_small_images_without_a_secret() {
    let visible = MarkOptions { invisible_mark: InvisibleMark::Disabled, ..options() };
    assert!(watermark_png(&sample(32, 32, 255), &visible, None).is_ok());
    assert!(matches!(
        watermark_png(&sample(32, 32, 255), &options(), None),
        Err(EngineError::Codec(CodecError::TooFewCarrierBlocks { .. }))
    ));
}

#[test]
fn output_is_opaque_and_source_is_untouched() {
    let source = sample(512, 384, 80);
    let copy = source.clone();
    let output = watermark_png(&source, &options(), None).unwrap();
    assert!(decoded(&output).pixels().all(|pixel| pixel[3] == 255));
    assert_eq!(source, copy);
}

#[test]
fn an_invisible_mark_without_a_key_is_refused_before_decoding() {
    assert!(matches!(
        watermark_png(b"not an image", &MarkOptions::default(), None),
        Err(EngineError::Options(OptionsError::MissingKey))
    ));
    assert!(watermark_png(b"not an image", &visible_only(), None).is_err());
}
