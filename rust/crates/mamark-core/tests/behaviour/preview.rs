use crate::support::{KEY, decoded, edge, keyed, label, png, visible_only};
use mamark_core::{Density, MarkOptions, PreviewOptions, preview_png, watermark_png};

fn sample(width: u32, height: u32) -> Vec<u8> {
    png(width, height, |x, y| [((x * 3 + y) % 220) as u8, ((y * 7 + x) % 210) as u8, 170, 160])
}

#[test]
fn native_preview_matches_visible_export_pixel_for_pixel() {
    let input = sample(320, 240);
    let original = input.clone();
    for crossed in [false, true] {
        for density in [1, 3, 5] {
            let options = MarkOptions {
                label: label("COPIE / SOCIETE TEST"),
                crossed,
                density: Density::new(density).unwrap(),
                ..visible_only()
            };
            let preview = preview_png(&input, &PreviewOptions::from(&options), None).unwrap();
            let export = watermark_png(&input, &options, None).unwrap();
            assert_eq!(preview, export);
        }
    }
    assert_eq!(input, original);
}

#[test]
fn downsampling_preserves_the_source_coordinate_system() {
    let source = sample(640, 480);
    let options = visible_only();
    let full = decoded(&watermark_png(&source, &options, None).unwrap());
    let preview = PreviewOptions { max_edge: edge(160), ..PreviewOptions::from(&options) };
    let actual = decoded(&preview_png(&source, &preview, None).unwrap());
    let expected = image::imageops::resize(&full, 160, 120, image::imageops::FilterType::Triangle);
    assert_eq!(actual, expected);
    assert!(actual.pixels().all(|pixel| pixel[3] == 255));
}

#[test]
fn preview_never_requires_or_serializes_the_secret() {
    let preview = PreviewOptions::from(&keyed("SYNTHETIC PREVIEW"));
    let json = serde_json::to_string(&preview).unwrap();
    assert!(!json.contains("key"));
    assert!(!json.contains(KEY));
    assert!(preview_png(&sample(32, 24), &preview, None).is_ok());
    assert!(serde_json::from_str::<PreviewOptions>(r#"{"key":"unexpected"}"#).is_err());
}

#[test]
fn rejects_invalid_dimensions_and_fonts() {
    for value in [4097, u32::MAX] {
        let options = PreviewOptions { max_edge: edge(value), ..Default::default() };
        assert!(preview_png(b"invalid", &options, None).is_err());
    }
    assert!(serde_json::from_str::<PreviewOptions>(r#"{"max_edge":0}"#).is_err());
    assert!(
        preview_png(&sample(32, 24), &PreviewOptions::default(), Some(b"invalid font")).is_err()
    );
}
