use std::fmt;

use super::{
    VersionCodeError,
    constants::{CODES_PER_RUN, MAX_ATTEMPT, MAX_VERSION_CODE, VERSION_CODE_BASE},
};

/// Android version code of one attempt of one workflow run.
///
/// Codes rise with the run number, then with the attempt, and leave the application version alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VersionCode(u64);

impl VersionCode {
    /// The code of one attempt of one run.
    ///
    /// # Errors
    ///
    /// A number is out of range, or the code would exceed what Google Play accepts.
    pub fn from_run(run_number: u64, attempt: u64) -> Result<Self, VersionCodeError> {
        if run_number < 1 {
            return Err(VersionCodeError::RunNumber);
        }
        if !(1..=MAX_ATTEMPT).contains(&attempt) {
            return Err(VersionCodeError::Attempt { maximum: MAX_ATTEMPT });
        }
        run_number
            .checked_mul(CODES_PER_RUN)
            .and_then(|codes| codes.checked_add(VERSION_CODE_BASE + attempt))
            .filter(|code| *code <= MAX_VERSION_CODE)
            .map(Self)
            .ok_or(VersionCodeError::Exhausted)
    }

    /// The number Android compares between two builds.
    pub fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for VersionCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_codes_rise_with_the_run_then_the_attempt_within_their_bounds() {
        let code = |number, attempt| VersionCode::from_run(number, attempt).unwrap();
        assert!(code(31, 1) < code(31, 2));
        assert!(code(31, 99) < code(32, 1));
        assert!(code(1, 1).0 > 2000);
        for (number, attempt) in [(0, 1), (1, 0), (1, 100), (2_100_000_000, 1), (u64::MAX, 1)] {
            assert!(VersionCode::from_run(number, attempt).is_err(), "{number} {attempt}");
        }
    }
}
