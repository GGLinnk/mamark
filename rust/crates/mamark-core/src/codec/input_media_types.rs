use crate::constants::INPUT_FORMATS;

/// Media types of the images the engine reads.
pub fn input_media_types() -> impl Iterator<Item = &'static str> {
    INPUT_FORMATS.iter().map(|format| format.to_mime_type())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_reads_png_jpeg_and_webp() {
        let types: Vec<_> = input_media_types().collect();
        assert_eq!(types, ["image/png", "image/jpeg", "image/webp"]);
    }
}
