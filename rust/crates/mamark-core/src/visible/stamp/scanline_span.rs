use crate::visible::constants::{FLAT_SLOPE, SPAN_PADDING};

/// Conservatively narrow a scanline to `low <= slope * x + offset <= high`.
///
/// The padding deliberately includes floating-point boundary pixels.
/// The mask lookup decides what is inked, so this clipping cannot add ink.
pub(super) fn intersect(span: &mut (f32, f32), slope: f32, offset: f32, low: f32, high: f32) {
    if slope.abs() < FLAT_SLOPE {
        if offset < low || offset > high {
            *span = (1.0, 0.0);
        }
        return;
    }
    let first = (low - offset) / slope;
    let last = (high - offset) / slope;
    span.0 = span.0.max(first.min(last) - SPAN_PADDING);
    span.1 = span.1.min(first.max(last) + SPAN_PADDING);
}

#[cfg(test)]
mod tests {
    use super::intersect;

    #[test]
    fn clipping_does_not_exclude_samples_inside_the_strip() {
        for slope in [-2.0, -0.2, 0.0, 0.2, 2.0] {
            for offset in [-100.0, 0.0, 70.0] {
                let mut span = (0.0, 999.0);
                intersect(&mut span, slope, offset, -20.0, 25.0);
                for x in 0..1000 {
                    if (-20.0..=25.0).contains(&(slope * x as f32 + offset)) {
                        assert!((span.0..=span.1).contains(&(x as f32)));
                    }
                }
            }
        }
    }
}
