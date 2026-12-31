use crate::support::{decoded, edge, label, png, visible_only};
use mamark_core::{
    Appearance, MarkOptions, Opacity, PreparedPreview, PreviewOptions, watermark_png,
};

fn source(width: u32, height: u32) -> Vec<u8> {
    png(width, height, |x, y| [(x % 251) as u8, (y % 241) as u8, 180, 210])
}

#[test]
fn one_to_one_prepared_preview_matches_export_pixels() {
    let input = source(320, 240);
    for appearance in [None, Some(Appearance { seed: 19, ..Default::default() })] {
        let mark = MarkOptions { appearance, ..visible_only() };
        let options = PreviewOptions { max_edge: edge(512), ..PreviewOptions::from(&mark) };
        let mut prepared = PreparedPreview::new(&input, &[], edge(512)).unwrap();
        let actual = prepared.render(&options).unwrap();
        assert_eq!(actual, decoded(&watermark_png(&input, &mark, None).unwrap()));
        // Encoding quality differs, decoded pixels must not.
        assert_eq!(decoded(&prepared.render_png(&options).unwrap()), actual);
        assert_eq!(prepared.render(&options).unwrap(), actual);
    }
}

#[test]
fn retained_image_is_bounded_and_renders_again_after_a_change() {
    let input = source(1600, 1200);
    let mut prepared = PreparedPreview::new(&input, &[], edge(400)).unwrap();
    drop(input); // The session owns everything it renders from.
    assert_eq!(prepared.dimensions(), (400, 300));
    let mut options = PreviewOptions { max_edge: edge(400), ..Default::default() };
    let first = prepared.render(&options).unwrap();
    options.opacity = Opacity::new(0.7).unwrap();
    let second = prepared.render(&options).unwrap();
    assert_ne!(first, second);
    options.opacity = Opacity::default();
    assert_eq!(first, prepared.render(&options).unwrap());
}

#[test]
fn rejects_invalid_resolution_font_and_changed_session_dimensions() {
    for value in [2049, u32::MAX] {
        assert!(PreparedPreview::new(b"invalid", &[], edge(value)).is_err());
    }
    let input = source(32, 24);
    assert!(PreparedPreview::new(&input, b"invalid font", edge(400)).is_err());
    let mut prepared = PreparedPreview::new(&input, &[], edge(400)).unwrap();
    assert!(prepared.render(&PreviewOptions::default()).is_err());
}

#[test]
fn a_new_label_or_size_is_rasterized_again() {
    let input = source(320, 240);
    let mut prepared = PreparedPreview::new(&input, &[], edge(512)).unwrap();
    let mut options = PreviewOptions { max_edge: edge(512), ..Default::default() };
    let first = prepared.render(&options).unwrap();
    options.label = label("ANOTHER SYNTHETIC LABEL");
    let relabelled = prepared.render(&options).unwrap();
    assert_ne!(first, relabelled);
    let mut fresh = PreparedPreview::new(&input, &[], edge(512)).unwrap();
    assert_eq!(relabelled, fresh.render(&options).unwrap());
}

#[test]
fn downscaled_sampling_keeps_source_layout_and_seed() {
    let input = png(400, 300, |_, _| [230, 230, 230, 255]);
    let options = MarkOptions {
        label: label("SYNTHETIC"),
        appearance: Some(Appearance { seed: 42, ..Default::default() }),
        ..visible_only()
    };
    let full = decoded(&watermark_png(&input, &options, None).unwrap());
    let mut prepared = PreparedPreview::new(&input, &[], edge(100)).unwrap();
    let small = prepared
        .render(&PreviewOptions { max_edge: edge(100), ..PreviewOptions::from(&options) })
        .unwrap();
    assert_eq!(small.dimensions(), (100, 75));
    for (x, y, pixel) in small.enumerate_pixels() {
        assert_eq!(pixel, full.get_pixel(x * 4, y * 4));
    }
}
