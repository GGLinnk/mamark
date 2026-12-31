//! Bounded interactive preview: decode/resize once, rasterize text only when changed.
use super::downscale::downscale;
use super::glyph_cache::GlyphCache;
use crate::{
    EngineError, MaximumEdge, PreviewError, PreviewOptions, ResourceLimits, codec, visible,
};
use image::RgbaImage;

/// An interactive preview: the layout of the export, sampled at screen size.
///
/// Its pixels differ from those of a reduced export.
///
/// see also: `preview_png` for the exact pixels.
pub struct PreparedPreview {
    base: RgbaImage,
    source: (u32, u32),
    max_edge: MaximumEdge,
    font: Vec<u8>,
    glyphs: Option<GlyphCache>,
}

impl PreparedPreview {
    /// Decode and reduce the image of a session; an empty font means the built-in one.
    ///
    /// # Errors
    ///
    /// The edge is too large for a session, or the font or the image is refused or unreadable.
    pub fn new(input: &[u8], font: &[u8], max_edge: MaximumEdge) -> Result<Self, EngineError> {
        Self::new_within(&ResourceLimits::default(), input, font, max_edge)
    }

    /// `new` under the given resource limits.
    ///
    /// # Errors
    ///
    /// As `new`.
    pub fn new_within(
        limits: &ResourceLimits,
        input: &[u8],
        font: &[u8],
        max_edge: MaximumEdge,
    ) -> Result<Self, EngineError> {
        if max_edge.value() > limits.max_session_edge {
            return Err(PreviewError::SessionEdgeOutOfRange {
                value: max_edge.value(),
                maximum: limits.max_session_edge,
            }
            .into());
        }
        visible::check_font_size(font, limits.max_font_bytes)?;
        // Reject an invalid font before allocating or decoding the source image.
        if !font.is_empty() {
            visible::parse_font(font)?;
        }
        let mut image = codec::decode(limits, input, codec::Purpose::Drawing { invisible: false })?;
        codec::flatten_alpha(&mut image);
        let source = image.dimensions();
        let base = downscale(image, max_edge.value());
        Ok(Self { base, source, max_edge, font: font.to_vec(), glyphs: None })
    }

    /// Width and height of the retained image.
    pub fn dimensions(&self) -> (u32, u32) {
        self.base.dimensions()
    }

    /// Draw the settings on a copy of the retained image.
    ///
    /// Only one text mask is retained.
    /// Neither the encoded input nor a secret is cached.
    ///
    /// # Errors
    ///
    /// The settings ask for another edge than the session, or are refused.
    pub fn render(&mut self, options: &PreviewOptions) -> Result<RgbaImage, EngineError> {
        if options.max_edge != self.max_edge {
            return Err(PreviewError::SessionEdgeMismatch {
                requested: options.max_edge.value(),
                prepared: self.max_edge.value(),
            }
            .into());
        }
        let layer = options.visible_layer();
        layer.validate()?;
        let glyphs = match self.glyphs.take() {
            Some(glyphs) if glyphs.holds(layer.label, layer.font_size) => glyphs,
            _ => GlyphCache::rasterize(layer.label, layer.font_size, &self.font)?,
        };
        let glyphs = self.glyphs.insert(glyphs);
        let mut image = self.base.clone();
        visible::apply_mask(&mut image, layer, glyphs.mask(), self.source);
        Ok(image)
    }

    /// Render and encode for display, faster and larger than the final export.
    ///
    /// # Errors
    ///
    /// As `render`, or the PNG cannot be encoded.
    pub fn render_png(&mut self, options: &PreviewOptions) -> Result<Vec<u8>, EngineError> {
        let image = self.render(options)?;
        Ok(codec::encode_for_display(&image)?)
    }
}
