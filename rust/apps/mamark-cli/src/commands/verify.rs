use super::constants::PERCENT_PER_UNIT;
use super::{CommandError, Outcome};
use crate::io::{InputRole, read};
use mamark_core::{Label, ResourceLimits, SecretKey, verify_image_within};
use std::path::Path;

/// Print whether an image carries the mark of a label and a key.
pub(super) fn verify(
    input: &Path,
    label: String,
    key: String,
    json: bool,
    limits: ResourceLimits,
) -> Result<Outcome, CommandError> {
    let image = read(input, InputRole::Image, limits.max_input_bytes)?;
    let report = verify_image_within(&limits, &image, &Label::new(label)?, &SecretKey::new(key)?)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report).map_err(CommandError::Report)?);
    } else {
        println!(
            "Marker: {} ({}/{} bits; {:.1}% carriers)",
            if report.detected { "detected" } else { "not detected" },
            report.matching_bits,
            report.total_bits,
            report.matching_carriers * PERCENT_PER_UNIT
        );
    }
    Ok(if report.detected { Outcome::Completed } else { Outcome::NotDetected })
}
