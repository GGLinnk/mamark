//! Every resource bound can be lowered or raised by a library caller.

use crate::support::{KEY, decoded, edge, flat_png, key, label, visible_only};
use mamark_core::{
    CodecError, EngineError, FontError, MAXIMUM_RENDERED_SIDE, OptionsError, PreparedPreview,
    PreviewError, PreviewOptions, ResourceLimits, preview_png, preview_png_within,
    verify_image_within, watermark_png, watermark_png_within,
};

fn refusal(limits: ResourceLimits, font: Option<&[u8]>) -> EngineError {
    watermark_png_within(&limits, &flat_png(64, 48), &visible_only(), font).unwrap_err()
}

#[test]
fn a_lowered_bound_refuses_what_the_default_accepts() {
    assert!(watermark_png(&flat_png(64, 48), &visible_only(), None).is_ok());
    let limits = ResourceLimits::default;
    assert!(matches!(
        refusal(ResourceLimits { max_input_bytes: 16, ..limits() }, None),
        EngineError::Codec(CodecError::InputTooLarge { maximum: 16, .. })
    ));
    assert!(matches!(
        refusal(ResourceLimits { max_pixels: 3071, ..limits() }, None),
        EngineError::Codec(CodecError::TooManyPixels { maximum: 3071, .. })
    ));
    assert!(matches!(
        refusal(ResourceLimits { max_image_side: 63, ..limits() }, None),
        EngineError::Codec(CodecError::SideTooLong { width: 64, height: 48, maximum: 63 })
    ));
    assert!(matches!(
        refusal(ResourceLimits { max_decode_allocation_bytes: 16, ..limits() }, None),
        EngineError::Codec(CodecError::DecodingTooLarge { maximum: 16, .. })
    ));
    assert!(matches!(
        refusal(ResourceLimits { max_font_bytes: 4, ..limits() }, Some(b"12345")),
        EngineError::Font(FontError::TooLarge { bytes: 5, maximum: 4 })
    ));
}

#[test]
fn a_lowered_bound_applies_to_verification() {
    let limits = ResourceLimits { max_pixels: 1, ..Default::default() };
    let report = verify_image_within(&limits, &flat_png(256, 192), &label("SYNTHETIC"), &key(KEY));
    assert!(matches!(report, Err(EngineError::Codec(CodecError::TooManyPixels { .. }))));
}

#[test]
fn a_raised_preview_bound_accepts_what_the_default_refuses() {
    let source = flat_png(64, 48);
    let options = PreviewOptions { max_edge: edge(5000), ..Default::default() };
    assert!(matches!(
        preview_png(&source, &options, None),
        Err(EngineError::Options(OptionsError::PreviewEdgeOutOfRange { .. }))
    ));
    let limits = ResourceLimits { max_preview_edge: 5000, ..Default::default() };
    assert!(preview_png_within(&limits, &source, &options, None).is_ok());
}

#[test]
fn a_session_bound_can_move_both_ways() {
    let source = flat_png(64, 48);
    assert!(matches!(
        PreparedPreview::new(&source, &[], edge(4096)),
        Err(EngineError::Preview(PreviewError::SessionEdgeOutOfRange { .. }))
    ));
    let raised = ResourceLimits { max_session_edge: 4096, ..Default::default() };
    assert!(PreparedPreview::new_within(&raised, &source, &[], edge(4096)).is_ok());
    let lowered = ResourceLimits { max_session_edge: 32, ..Default::default() };
    assert!(PreparedPreview::new_within(&lowered, &source, &[], edge(33)).is_err());
}

#[test]
fn a_raised_allocation_need_is_held_by_the_allocation_bound() {
    let limits = ResourceLimits { max_decode_allocation_bytes: 8 * 1024, ..Default::default() };
    // 64 x 64 pixels take 16 KiB once decoded, more than the decoder is allowed for itself.
    let refused = watermark_png_within(&limits, &flat_png(64, 64), &visible_only(), None);
    assert!(matches!(
        refused,
        Err(EngineError::Codec(CodecError::DecodingTooLarge { maximum: 8192, source: None }))
    ));
}

#[test]
fn a_side_past_its_bound_is_not_a_damaged_image() {
    let refused = watermark_png(&flat_png(32_769, 1), &visible_only(), None).unwrap_err();
    assert!(
        matches!(
            refused,
            EngineError::Codec(CodecError::SideTooLong { width: 32_769, maximum: 32_768, .. })
        ),
        "{refused:?}"
    );
}

#[test]
fn a_raised_side_bound_marks_an_image_wider_than_the_default_accepts() {
    let source = flat_png(47_000, 64);
    let limits = ResourceLimits { max_image_side: 60_000, ..Default::default() };
    let marked = watermark_png_within(&limits, &source, &visible_only(), None).unwrap();
    assert_eq!(decoded(&marked).dimensions(), (47_000, 64));
}

#[test]
fn no_bound_lets_a_mark_be_drawn_past_the_side_the_renderer_holds() {
    let source = flat_png(MAXIMUM_RENDERED_SIDE + 1, 1);
    let limits = ResourceLimits { max_image_side: u32::MAX, ..Default::default() };
    let is_refused = |error: EngineError| {
        matches!(
            error,
            EngineError::Codec(CodecError::SideNotRenderable {
                maximum: MAXIMUM_RENDERED_SIDE,
                ..
            })
        )
    };
    // The session comes first: without the refusal it returns, where a render would run for hours.
    let session = PreparedPreview::new_within(&limits, &source, &[], edge(64));
    assert!(is_refused(session.err().unwrap()));
    let options = PreviewOptions::default();
    assert!(is_refused(preview_png_within(&limits, &source, &options, None).unwrap_err()));
}

#[test]
fn the_allocation_bound_holds_the_image_worked_on_whatever_the_file_stores() {
    let grey = image::GrayImage::from_pixel(64, 64, image::Luma([200]));
    let mut source = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(grey).write_to(&mut source, image::ImageFormat::Png).unwrap();
    // 4 KiB as the file stores it, 16 KiB with four channels.
    let limits = ResourceLimits { max_decode_allocation_bytes: 8 * 1024, ..Default::default() };
    let refused = watermark_png_within(&limits, &source.into_inner(), &visible_only(), None);
    assert!(matches!(
        refused,
        Err(EngineError::Codec(CodecError::DecodingTooLarge { maximum: 8192, source: None }))
    ));
}
