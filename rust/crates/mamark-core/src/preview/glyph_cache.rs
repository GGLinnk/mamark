use crate::{FontError, FontSize, Label, visible};
use image::GrayImage;

/// The last rasterized label, reused while its text and size are unchanged.
pub(super) struct GlyphCache {
    label: Label,
    font_size: FontSize,
    mask: GrayImage,
}

impl GlyphCache {
    pub(super) fn rasterize(
        label: &Label,
        font_size: FontSize,
        font: &[u8],
    ) -> Result<Self, FontError> {
        let mask = visible::rasterize(label.as_str(), font_size.value(), Some(font))?;
        Ok(Self { label: label.clone(), font_size, mask })
    }

    pub(super) fn holds(&self, label: &Label, font_size: FontSize) -> bool {
        &self.label == label && self.font_size == font_size
    }

    pub(super) fn mask(&self) -> &GrayImage {
        &self.mask
    }
}
