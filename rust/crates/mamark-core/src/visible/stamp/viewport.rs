//! Source-space placement sampled into an output-sized viewport.
#[derive(Clone, Copy)]
pub(in crate::visible) struct Viewport {
    pub(in crate::visible) width: i32,
    pub(in crate::visible) height: i32,
    pub(in crate::visible) scale_x: f32,
    pub(in crate::visible) scale_y: f32,
}

impl Viewport {
    pub(in crate::visible) fn new(source: (u32, u32), output: (u32, u32)) -> Self {
        Self {
            width: source.0 as i32,
            height: source.1 as i32,
            scale_x: output.0 as f32 / source.0 as f32,
            scale_y: output.1 as f32 / source.1 as f32,
        }
    }

    /// First and last output columns of a source interval, inside an image of this width.
    pub(in crate::visible) fn columns(
        self,
        left: f32,
        right: f32,
        output_width: u32,
    ) -> (i32, i32) {
        clipped(left * self.scale_x, right * self.scale_x, output_width)
    }

    /// First and last output rows of a source interval, inside an image of this height.
    pub(in crate::visible) fn rows(self, top: f32, bottom: f32, output_height: u32) -> (i32, i32) {
        clipped(top * self.scale_y, bottom * self.scale_y, output_height)
    }
}

fn clipped(low: f32, high: f32, size: u32) -> (i32, i32) {
    ((low.floor() as i32).max(0), (high.ceil() as i32).min(size as i32 - 1))
}
