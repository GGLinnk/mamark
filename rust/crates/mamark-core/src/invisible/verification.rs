use serde::{Deserialize, Serialize};

/// Outcome of reading an invisible mark against one identity.
#[derive(Debug, Serialize, Deserialize)]
pub struct Verification {
    /// Whether both the bit votes and the carrier agreement reach their thresholds.
    pub detected: bool,
    /// Payload bits rebuilt by majority vote that match the identity.
    pub matching_bits: usize,
    /// Payload bits a mark carries.
    pub total_bits: usize,
    /// Share of the carriers, from 0 to 1, that hold the expected bit.
    pub matching_carriers: f32,
    /// Carriers read.
    pub carriers: usize,
}
