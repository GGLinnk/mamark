use super::read_font::read_font;
use super::{CommandError, Outcome};
use crate::args::{ImageIo, VisibleArgs};
use crate::io::{InputRole, read, write_png};
use mamark_core::{ResourceLimits, watermark_png_within};

/// Write the protected PNG of an image.
pub(super) fn mark(
    io: ImageIo,
    visible: VisibleArgs,
    mut limits: ResourceLimits,
    key: String,
    invisible: bool,
) -> Result<Outcome, CommandError> {
    let (options, font) = visible.into_mark_options(key, invisible)?;
    options.validate()?;
    limits.max_font_bytes = font.max_font_bytes;
    let font = read_font(&font, &io.input)?;
    let input = read(&io.input, InputRole::Image, limits.max_input_bytes)?;
    let output = watermark_png_within(&limits, &input, &options, font.as_deref())?;
    write_png(&io.output, &output)?;
    eprintln!("Protected PNG generated.");
    Ok(Outcome::Completed)
}
