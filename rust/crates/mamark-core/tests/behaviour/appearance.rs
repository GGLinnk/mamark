use crate::support::{appearance_with, flat_png, label, visible_only};
use mamark_core::{
    Appearance, AppearanceSetting, EngineError, MarkOptions, PreviewOptions, preview_png,
    watermark_png,
};

#[test]
fn appearance_is_reproducible_and_preview_matches_the_visible_export() {
    let source = flat_png(512, 384);
    let options = MarkOptions {
        label: label("SYNTHETIC COPY"),
        appearance: Some(Appearance { seed: 12345, ..Default::default() }),
        ..visible_only()
    };
    let preview = preview_png(&source, &PreviewOptions::from(&options), None).unwrap();
    assert_eq!(preview, watermark_png(&source, &options, None).unwrap());
    assert_eq!(preview, preview_png(&source, &PreviewOptions::from(&options), None).unwrap());
    let mut other = options.clone();
    other.appearance.as_mut().unwrap().seed += 1;
    assert_ne!(preview, watermark_png(&source, &other, None).unwrap());
}

#[test]
fn invalid_visual_parameters_fail_before_decoding() {
    for setting in AppearanceSetting::ALL {
        let (minimum, maximum) = setting.range().into_inner();
        for value in [f32::NAN, f32::INFINITY, minimum - 1.0, maximum + 1.0] {
            let appearance = Some(appearance_with(setting, value));
            let options = MarkOptions { appearance, ..visible_only() };
            assert!(options.validate().is_err(), "{setting:?} {value}");
            let refused = watermark_png(b"invalid", &options, None);
            assert!(matches!(refused, Err(EngineError::Options(_))), "{setting:?} {value}");
        }
    }
}
