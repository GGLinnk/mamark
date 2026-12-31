/// Colours the stamps cycle through, as red, green and blue.
pub(super) const PALETTE: [[u8; 3]; 4] =
    [[232, 42, 66], [25, 84, 220], [239, 163, 22], [95, 38, 168]];

/// Rows of stamps are `DENSITY_SPACING_CEILING - density` font sizes apart.
pub(super) const DENSITY_SPACING_CEILING: i32 = 7;
/// Smallest distance between two rows of stamps, in pixels.
pub(super) const MINIMUM_ROW_STRIDE: i32 = 52;
/// Space between two stamps of a row, in font sizes.
pub(super) const COLUMN_GAP_FONT_SIZES: i32 = 2;
/// Smallest distance between two stamps of a row, in pixels.
pub(super) const MINIMUM_COLUMN_STRIDE: i32 = 100;
/// The grid overruns every edge by the longest side divided by this, so that corners are covered.
pub(super) const OVERRUN_DIVISOR: i32 = 2;
/// One row in this many is shifted along the line.
pub(super) const ROW_STAGGER_PERIOD: u32 = 2;
/// A shifted row starts this fraction of a column later.
pub(super) const ROW_STAGGER_DIVISOR: i32 = 2;

/// One stamp in this many, in checkerboard order, carries a crossing stamp.
pub(super) const CROSSING_PERIOD: u32 = 2;
/// A crossing stamp starts this fraction of a column after the main one.
pub(super) const CROSSING_SHIFT_DIVISOR: i32 = 3;
/// A crossing stamp takes the colour this many palette entries ahead.
pub(super) const CROSSING_COLOR_SHIFT: u32 = 2;
/// Opacity of a crossing stamp relative to a main one.
pub(super) const CROSSING_OPACITY_RATIO: f32 = 0.76;
/// Rotation of the main stamps of the uniform layout, in degrees.
pub(super) const UNIFORM_ANGLE_DEGREES: f32 = -23.0;
/// Rotation of the crossing stamps of the uniform layout, in degrees.
pub(super) const UNIFORM_CROSSING_ANGLE_DEGREES: f32 = 25.0;

/// Opacity of the two diagonal lines relative to the stamps.
pub(super) const LINE_OPACITY_RATIO: f32 = 0.42;
/// Pixels drawn on each side of a diagonal line.
pub(super) const LINE_HALF_WIDTH: i32 = 1;

/// Divisor giving the centre of a mask from its size.
pub(super) const CENTER_DIVISOR: f32 = 2.0;
/// Pixels added around an upright mask so that its rotated bounds hold every sample.
pub(super) const STAMP_BOUND_MARGIN: f32 = 1.0;
/// Pixels added around the waved and slanted mask before its rotated bounds are taken.
pub(super) const SHAPE_SAMPLE_MARGIN: f32 = 2.0;
/// Pixels added to the rounded bounds of a shaped stamp.
pub(super) const SHAPE_BOUND_ROUNDING_MARGIN: i32 = 1;
/// Pixels added around the wave when a scanline is clipped.
pub(super) const WAVE_BAND_MARGIN: f32 = 1.0;
/// Wave periods along one label.
pub(super) const WAVE_CYCLES_PER_LABEL: f32 = 3.0;
/// Below this slope a scanline constraint does not depend on the column.
pub(super) const FLAT_SLOPE: f32 = 1.0e-12;
/// Columns kept on both sides of a clipped scanline against rounding.
pub(super) const SPAN_PADDING: f32 = 2.0;

/// Domain separating the layout digest of a seeded appearance.
pub(super) const APPEARANCE_DOMAIN: &[u8] = b"mamark/appearance/v1\0";
/// Half the range of a digest byte, mapping it to [-1, 1].
pub(super) const JITTER_HALF_RANGE: f32 = 127.5;
/// Largest change of a colour channel at full colour jitter.
pub(super) const COLOR_JITTER_AMPLITUDE: f32 = 64.0;
/// Largest shift of a stamp, as a share of `spacing_jitter` times the grid stride.
pub(super) const SPACING_JITTER_RATIO: f32 = 0.5;
/// Largest horizontal shear of a slanted stamp.
pub(super) const MAXIMUM_SLANT: f32 = 0.22;
/// Faintest seeded stamp, so that it stays visible.
pub(super) const VARIED_MINIMUM_OPACITY: f32 = 0.05;
/// Strongest seeded stamp, so that the document stays readable.
pub(super) const VARIED_MAXIMUM_OPACITY: f32 = 0.85;

/// Side of a built-in glyph, in font pixels.
pub(super) const BITMAP_GLYPH_SIDE: u32 = 8;
/// Width of a built-in glyph and its spacing column, in font pixels.
pub(super) const BITMAP_ADVANCE: u32 = BITMAP_GLYPH_SIDE + 1;
/// Height of a built-in line with one empty row above and below, in font pixels.
pub(super) const BITMAP_LINE_HEIGHT: u32 = BITMAP_GLYPH_SIDE + 2;
/// Smallest number of image pixels per font pixel.
pub(super) const BITMAP_MINIMUM_SCALE: u32 = 2;
/// Glyph drawn for a character the built-in font lacks.
pub(super) const BITMAP_FALLBACK_CHARACTER: char = '?';

/// Empty border of an outline mask, in pixels.
pub(super) const OUTLINE_PADDING: u32 = 8;
/// Width reserved beyond the advances for side bearings and kerning, in pixels.
pub(super) const OUTLINE_WIDTH_SLACK: f32 = 12.0;
/// Height of an outline mask, in font sizes, before its border.
pub(super) const OUTLINE_HEIGHT_FONT_SIZES: u32 = 2;
/// Widest outline mask, which cuts a longer text.
pub(super) const MAXIMUM_OUTLINE_WIDTH: u32 = 30_000;
