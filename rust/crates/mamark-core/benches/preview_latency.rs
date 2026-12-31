//! Latency of the previews of a synthetic 4000 x 3000 image reduced to 1024 pixels.
//!
//! The timings are those of the machine that runs the benchmark, never of a phone.

use criterion::{Criterion, criterion_group, criterion_main};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use mamark_core::{Appearance, Label, MaximumEdge, PreparedPreview, PreviewOptions, preview_png};
use std::hint::black_box;
use std::io::Cursor;

const WIDTH: u32 = 4000;
const HEIGHT: u32 = 3000;
const PREVIEW_EDGE: u32 = 1024;
/// Smallest sample criterion accepts, as one exact render takes a large part of a second.
const SAMPLES: usize = 10;

fn source() -> Vec<u8> {
    let pixels = RgbaImage::from_fn(WIDTH, HEIGHT, |x, y| {
        Rgba([(x % 251) as u8, (y % 241) as u8, 170, 255])
    });
    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(pixels)
        .write_to(&mut output, ImageFormat::Png)
        .expect("an in-memory PNG is always written");
    output.into_inner()
}

fn preview_latency(criterion: &mut Criterion) {
    let input = source();
    let edge = MaximumEdge::new(PREVIEW_EDGE).expect("the edge is above zero");
    let options = PreviewOptions {
        label: Label::new("COPIE POUR ORGANISME SYNTHETIQUE / USAGE TEST")
            .expect("the label is within its bounds"),
        max_edge: edge,
        appearance: Some(Appearance { seed: 42, ..Default::default() }),
        ..Default::default()
    };
    let mut group = criterion.benchmark_group("preview");
    group.sample_size(SAMPLES);
    group.bench_function("exact", |bencher| {
        bencher.iter(|| preview_png(black_box(&input), &options, None).expect("valid request"));
    });
    group.bench_function("session_preparation", |bencher| {
        bencher.iter(|| PreparedPreview::new(black_box(&input), &[], edge).expect("valid request"));
    });
    let mut session = PreparedPreview::new(&input, &[], edge).expect("valid request");
    group.bench_function("session_render_png", |bencher| {
        bencher.iter(|| session.render_png(black_box(&options)).expect("valid request"));
    });
    group.finish();
}

criterion_group!(benches, preview_latency);
criterion_main!(benches);
