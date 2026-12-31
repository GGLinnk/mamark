//! Checked settings: what each accepts, what they look like in JSON and what they never show.

use crate::support::{KEY, appearance_with, keyed, visible_only};
use mamark_core::{
    AppearanceSetting, Density, FontSize, InvisibleMark, Label, MarkOptions, MaximumEdge, Opacity,
    PreviewOptions, SecretKey, UncheckedMarkOptions, UncheckedPreviewOptions,
};
use serde_json::json;

#[test]
fn each_type_accepts_exactly_its_range() {
    assert!(Label::new("x".repeat(240)).is_ok());
    assert!(Label::new("x".repeat(241)).is_err());
    assert!(Label::new(" \t ").is_err());
    assert!(SecretKey::new("k".repeat(24)).is_ok());
    assert!(SecretKey::new("k".repeat(1024)).is_ok());
    assert!(SecretKey::new("k".repeat(23)).is_err());
    assert!(SecretKey::new("k".repeat(1025)).is_err());
    assert!([0.1, 0.8].into_iter().all(|value| Opacity::new(value).is_ok()));
    assert!([0.09, 0.81, f32::NAN].into_iter().all(|value| Opacity::new(value).is_err()));
    assert!([1, 5].into_iter().all(|value| Density::new(value).is_ok()));
    assert!([0, 6].into_iter().all(|value| Density::new(value).is_err()));
    assert!([14, 100].into_iter().all(|value| FontSize::new(value).is_ok()));
    assert!([13, 101].into_iter().all(|value| FontSize::new(value).is_err()));
    assert!(MaximumEdge::new(0).is_err());
    assert!(MaximumEdge::new(1).is_ok());
}

#[test]
fn each_appearance_setting_accepts_the_range_it_publishes() {
    for setting in AppearanceSetting::ALL {
        let (minimum, maximum) = setting.range().into_inner();
        let beyond = [(minimum - 0.1, false), (maximum + 0.1, false)];
        for (value, accepted) in [(minimum, true), (maximum, true)].into_iter().chain(beyond) {
            let appearance = appearance_with(setting, value);
            assert_eq!(appearance.validate().is_ok(), accepted, "{setting:?} {value}");
        }
    }
}

#[test]
fn a_label_is_kept_byte_for_byte() {
    let text = "  Copie É / e\u{301}  ";
    assert_eq!(Label::new(text).unwrap().as_str(), text);
}

#[test]
fn settings_keep_their_json_fields() {
    let mark = serde_json::to_value(keyed("SYNTHETIC")).unwrap();
    assert_eq!(
        mark,
        json!({
            "label": "SYNTHETIC", "key": KEY, "opacity": 0.42_f32, "density": 3,
            "font_size": 32, "crossed": true, "invisible": true, "appearance": null
        })
    );
    let preview = serde_json::to_value(PreviewOptions::from(&keyed("SYNTHETIC"))).unwrap();
    assert_eq!(
        preview,
        json!({
            "label": "SYNTHETIC", "opacity": 0.42_f32, "density": 3, "font_size": 32,
            "crossed": true, "max_edge": 1600, "appearance": null
        })
    );
}

#[test]
fn absent_json_fields_take_the_defaults_and_ask_for_a_key() {
    let options: MarkOptions = serde_json::from_str("{}").unwrap();
    assert!(matches!(options.invisible_mark, InvisibleMark::KeyMissing));
    assert_eq!(options.label, Label::default());
    assert!(options.crossed);
}

#[test]
fn a_visible_only_export_ignores_the_key_field() {
    let options: MarkOptions =
        serde_json::from_value(json!({"invisible": false, "key": "short"})).unwrap();
    assert!(matches!(options.invisible_mark, InvisibleMark::Disabled));
    let written = serde_json::to_value(visible_only()).unwrap();
    assert_eq!(written["invisible"], false);
    assert_eq!(written["key"], "");
}

#[test]
fn unknown_or_refused_json_values_fail_closed() {
    for text in [
        r#"{"invisble":true}"#,
        r#"{"key":"short"}"#,
        r#"{"label":"  "}"#,
        r#"{"opacity":0.81}"#,
        r#"{"appearance":{"wave":1.5}}"#,
    ] {
        assert!(serde_json::from_str::<MarkOptions>(text).is_err(), "{text}");
    }
}

#[test]
fn debug_output_shows_neither_label_nor_key() {
    const LABEL: &str = "SYNTHETIC CONFIDENTIAL LABEL";
    let options = keyed(LABEL);
    let unchecked = UncheckedMarkOptions::from(options.clone());
    let preview = PreviewOptions::from(&options);
    for output in [
        format!("{options:?}"),
        format!("{unchecked:?}"),
        format!("{preview:?}"),
        format!("{:?}", UncheckedPreviewOptions::from(preview.clone())),
    ] {
        assert!(!output.contains(LABEL), "{output}");
        assert!(!output.contains(KEY), "{output}");
    }
}
