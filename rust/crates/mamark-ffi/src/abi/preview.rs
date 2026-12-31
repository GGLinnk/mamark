use super::MamarkResult;
use super::foreign_input::foreign_input;
use super::panic_guard::panic_guard;
use crate::error::{AbiError, InputPart};
use mamark_request::optional_font;

/// Render a visible-only preview from the JSON of the preview settings, which have no key.
///
/// # Safety
///
/// Each non-null pointer references as many readable bytes as its length says.
/// Nothing mutates them until the call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mamark_preview(
    input: *const u8,
    input_len: usize,
    json: *const u8,
    json_len: usize,
    font: *const u8,
    font_len: usize,
) -> MamarkResult {
    panic_guard(|| {
        // SAFETY: the allocations are valid by the caller's contract.
        let input = unsafe { foreign_input(input, input_len, InputPart::Image) }?;
        // SAFETY: as above.
        let json = unsafe { foreign_input(json, json_len, InputPart::Options) }?;
        // SAFETY: as above.
        let font = unsafe { foreign_input(font, font_len, InputPart::Font) }?;
        let options = mamark_request::preview_options(json)?;
        mamark_core::preview_png(input, &options, optional_font(font)).map_err(AbiError::from)
    })
}
