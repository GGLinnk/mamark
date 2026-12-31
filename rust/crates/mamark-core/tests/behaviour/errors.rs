//! Each refusal has its own typed cause, keeps its source and discloses no identity.

use crate::support::{KEY, edge, flat_png, key, keyed, label};
use mamark_core::{
    Appearance, AppearanceSetting, CodecError, Density, EngineError, FontError, FontSize, Label,
    MarkOptions, MaximumEdge, Opacity, OptionsError, PreparedPreview, PreviewError, PreviewOptions,
    SecretKey, preview_png, verify_image, watermark_png,
};
use std::error::Error;

const LABEL: &str = "SYNTHETIC CONFIDENTIAL LABEL";

fn options() -> MarkOptions {
    keyed(LABEL)
}

#[test]
fn every_refused_value_has_its_own_cause() {
    use OptionsError as Cause;
    assert!(matches!(Label::new("  "), Err(Cause::BlankLabel)));
    assert!(matches!(
        Label::new("x".repeat(241)),
        Err(Cause::LabelTooLong { characters: 241, maximum: 240 })
    ));
    assert!(matches!(SecretKey::new("k".repeat(23)), Err(Cause::KeyTooShort { minimum: 24 })));
    assert!(matches!(SecretKey::new("k".repeat(1025)), Err(Cause::KeyTooLong { maximum: 1024 })));
    assert!(matches!(Opacity::new(0.81), Err(Cause::OpacityOutOfRange { .. })));
    assert!(matches!(
        Density::new(6),
        Err(Cause::DensityOutOfRange { value: 6, minimum: 1, maximum: 5 })
    ));
    assert!(matches!(
        FontSize::new(13),
        Err(Cause::FontSizeOutOfRange { value: 13, minimum: 14, maximum: 100 })
    ));
    assert!(matches!(MaximumEdge::new(0), Err(Cause::NoPreviewEdge)));
}

#[test]
fn every_refused_request_has_its_own_cause() {
    use EngineError::Options;
    use OptionsError as Cause;
    let source = flat_png(512, 384);
    assert!(matches!(
        watermark_png(&source, &MarkOptions::default(), None),
        Err(Options(Cause::MissingKey))
    ));
    let appearance = Appearance { wave: 1.5, ..Default::default() };
    assert!(matches!(
        watermark_png(&source, &MarkOptions { appearance: Some(appearance), ..options() }, None),
        Err(Options(Cause::AppearanceOutOfRange { setting: AppearanceSetting::Wave, .. }))
    ));
    let preview = PreviewOptions { max_edge: edge(4097), ..Default::default() };
    assert!(matches!(
        preview_png(&source, &preview, None),
        Err(Options(Cause::PreviewEdgeOutOfRange { value: 4097, maximum: 4096 }))
    ));
}

#[test]
fn an_unreadable_image_says_why_and_keeps_the_decoder_cause() {
    let unsupported = watermark_png(b"GIF89a", &options(), None).unwrap_err();
    assert!(matches!(unsupported, EngineError::Codec(CodecError::UnsupportedFormat)));

    let truncated = flat_png(512, 384)[..40].to_vec();
    let damaged = watermark_png(&truncated, &options(), None).unwrap_err();
    assert!(matches!(damaged, EngineError::Codec(CodecError::Decode(_))));
    let cause = damaged.source().expect("the decoder cause is kept").to_string();
    let message = damaged.message_with_causes();
    assert!(message.starts_with(&format!("{damaged}: {cause}")), "{message}");

    let small = watermark_png(&flat_png(64, 64), &options(), None).unwrap_err();
    assert!(matches!(
        small,
        EngineError::Codec(CodecError::TooFewCarrierBlocks { blocks: 64, minimum: 768 })
    ));
}

#[test]
fn an_unusable_font_or_session_has_its_own_cause() {
    let source = flat_png(512, 384);
    let invalid = watermark_png(&source, &options(), Some(b"not a font")).unwrap_err();
    assert!(matches!(invalid, EngineError::Font(FontError::Invalid(_))));
    assert!(invalid.source().is_some());

    let oversized = vec![0; mamark_core::MAX_FONT_BYTES + 1];
    assert!(matches!(
        watermark_png(&source, &options(), Some(&oversized)),
        Err(EngineError::Font(FontError::TooLarge { .. }))
    ));
    let small = flat_png(32, 24);
    assert!(matches!(
        PreparedPreview::new(&small, &[], edge(2049)),
        Err(EngineError::Preview(PreviewError::SessionEdgeOutOfRange { value: 2049, .. }))
    ));
    let mut session = PreparedPreview::new(&small, &[], edge(400)).unwrap();
    assert!(matches!(
        session.render(&PreviewOptions { max_edge: edge(300), ..Default::default() }),
        Err(EngineError::Preview(PreviewError::SessionEdgeMismatch {
            requested: 300,
            prepared: 400
        }))
    ));
}

#[test]
fn no_error_text_discloses_the_label_or_the_key() {
    let source = flat_png(512, 384);
    let appearance = Appearance { angle: 90.0, ..Default::default() };
    let errors = [
        watermark_png(&source, &MarkOptions { appearance: Some(appearance), ..options() }, None)
            .unwrap_err(),
        watermark_png(b"not an image", &options(), None).unwrap_err(),
        watermark_png(&flat_png(64, 64), &options(), None).unwrap_err(),
        watermark_png(&source, &options(), Some(b"not a font")).unwrap_err(),
        verify_image(b"not an image", &label(LABEL), &key(KEY)).unwrap_err(),
    ];
    for error in errors {
        for text in [error.message_with_causes(), format!("{error:?}")] {
            assert!(!text.contains(LABEL), "{text}");
            assert!(!text.contains(KEY), "{text}");
        }
    }
    let short = &KEY[..23];
    let refused = SecretKey::new(short).unwrap_err();
    assert!(!format!("{refused} {refused:?}").contains(short));
}
