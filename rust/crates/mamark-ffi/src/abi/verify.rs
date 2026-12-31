use super::MamarkResult;
use super::foreign_input::foreign_input;
use super::panic_guard::panic_guard;
use crate::error::{AbiError, InputPart};

/// Verify an image against the JSON of a label and a key.
///
/// The report says whether the mark is detected, not whether the document is authentic.
///
/// # Safety
///
/// Each non-null pointer references as many readable bytes as its length says.
/// Nothing mutates them until the call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mamark_verify(
    input: *const u8,
    input_len: usize,
    json: *const u8,
    json_len: usize,
) -> MamarkResult {
    panic_guard(|| {
        // SAFETY: the allocations are valid by the caller's contract.
        let input = unsafe { foreign_input(input, input_len, InputPart::Image) }?;
        // SAFETY: as above.
        let json = unsafe { foreign_input(json, json_len, InputPart::Options) }?;
        let (label, key) = mamark_request::identity(json)?;
        let report = mamark_core::verify_image(input, &label, &key)?;
        serde_json::to_vec(&report).map_err(AbiError::UnwritableResult)
    })
}
