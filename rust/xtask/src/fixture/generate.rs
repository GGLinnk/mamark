use std::path::Path;

use super::{
    FixtureError,
    constants::{COLOURS, COMMENT, COMMENT_KEYWORD, HEIGHT, PALETTE, TILE, WIDTH},
};
use crate::filesystem::{create_directories, write};

/// Write a two-colour checkerboard as a 1-bit indexed PNG carrying a text comment.
///
/// Missing folders of the destination are created.
///
/// # Errors
///
/// The image cannot be encoded or written.
pub fn generate(output: &Path) -> Result<(), FixtureError> {
    let mut content = Vec::new();
    let mut encoder = png::Encoder::new(&mut content, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::One);
    encoder.set_palette(PALETTE.as_slice());
    encoder.set_compression(png::Compression::High);
    encoder.add_text_chunk(COMMENT_KEYWORD.to_owned(), COMMENT.to_owned())?;
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&checkerboard())?;
    writer.finish()?;
    if let Some(parent) = output.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        create_directories(parent)?;
    }
    Ok(write(output, content)?)
}

/// Palette indices, eight pixels per byte with the leftmost in the highest bit.
fn checkerboard() -> Vec<u8> {
    let pixel = |x: u32, y: u32| u8::from((x / TILE + y / TILE) % COLOURS == 1);
    (0..HEIGHT)
        .flat_map(|y| {
            (0..WIDTH).step_by(u8::BITS as usize).map(move |left| {
                (left..left + u8::BITS).fold(0, |byte, x| (byte << 1) | pixel(x, y))
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{super::constants::FIXTURE, *};
    use crate::{digest::Sha256Digest, filesystem::read, repository::this_checkout};

    /// Digest `tests/fixtures/README.md` documents for the committed file.
    const COMMITTED: &str = "f97bc503ec676a1b3b5789c600f8d3c140f356af7ad69739e1a19d6f3468bda1";

    /// What two encodings of one image must share.
    struct Decoded {
        size: (u32, u32),
        pixels: Vec<u8>,
        /// Keyword and value of each text chunk.
        texts: Vec<(String, String)>,
    }

    /// Decode a PNG to RGB pixels.
    fn decode(content: Vec<u8>) -> Decoded {
        let mut decoder = png::Decoder::new(Cursor::new(content));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut pixels).unwrap();
        let info = reader.info();
        let texts = info
            .uncompressed_latin1_text
            .iter()
            .map(|chunk| (chunk.keyword.clone(), chunk.text.clone()))
            .collect();
        Decoded { size: (info.width, info.height), pixels, texts }
    }

    #[test]
    fn missing_folders_of_the_destination_are_created() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("target/nested/synthetic.png");
        generate(&output).unwrap();
        assert!(output.is_file());
    }

    #[test]
    fn the_generated_image_matches_the_committed_fixture() {
        let committed_path = FIXTURE.iter().fold(this_checkout(), |path, part| path.join(part));
        let committed = read(&committed_path).unwrap();
        assert_eq!(Sha256Digest::of(&committed).to_string(), COMMITTED);
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("synthetic.png");
        generate(&output).unwrap();
        let generated = decode(read(&output).unwrap());
        let committed = decode(committed);
        assert_eq!(generated.size, (WIDTH, HEIGHT));
        assert_eq!(generated.size, committed.size);
        assert!(generated.pixels == committed.pixels, "the pixels differ");
        assert_eq!(generated.texts, committed.texts);
        assert_eq!(generated.texts, [(COMMENT_KEYWORD.to_owned(), COMMENT.to_owned())]);
    }
}
