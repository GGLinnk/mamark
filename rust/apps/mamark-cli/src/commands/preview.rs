use super::read_font::read_font;
use super::{CommandError, Outcome};
use crate::args::{ImageIo, VisibleArgs};
use crate::io::{InputRole, read, write_png};
use mamark_core::{OptionsError, ResourceLimits, preview_png_within};

/// Write the visible-only preview of an image.
pub(super) fn preview(
    io: ImageIo,
    visible: VisibleArgs,
    mut limits: ResourceLimits,
    max_edge: u32,
) -> Result<Outcome, CommandError> {
    // Zero is refused here with the bound in force, which the engine names for a longer edge only.
    if max_edge == 0 {
        let maximum = limits.max_preview_edge;
        return Err(OptionsError::PreviewEdgeOutOfRange { value: max_edge, maximum }.into());
    }
    let (options, font) = visible.into_preview_options(max_edge)?;
    limits.max_font_bytes = font.max_font_bytes;
    let font = read_font(&font, &io.input)?;
    let input = read(&io.input, InputRole::Image, limits.max_input_bytes)?;
    let output = preview_png_within(&limits, &input, &options, font.as_deref())?;
    write_png(&io.output, &output)?;
    eprintln!("Visible-only preview generated; no invisible marker embedded.");
    Ok(Outcome::Completed)
}
