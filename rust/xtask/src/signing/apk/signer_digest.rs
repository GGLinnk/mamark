use super::{SignerError, constants::SIGNER_LINE};
use crate::digest::Sha256Digest;

/// Certificate digest of the only signer `apksigner` reports.
///
/// # Errors
///
/// The report names no signer, several signers, or an incomplete digest.
pub fn signer_digest(report: &str) -> Result<Sha256Digest, SignerError> {
    let mut signers = SIGNER_LINE.captures_iter(report);
    let (Some(signer), None) = (signers.next(), signers.next()) else {
        return Err(SignerError::Count { found: SIGNER_LINE.find_iter(report).count() });
    };
    Ok(Sha256Digest::parse_fingerprint(&signer[1])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_or_multiple_signers() {
        let valid = format!("Signer #1 certificate SHA-256 digest: {}\n", "ab".repeat(32));
        assert_eq!(signer_digest(&valid).unwrap().to_string(), "ab".repeat(32));
        assert_eq!(
            signer_digest(&valid.replace('\n', "\r\n")).unwrap().to_string(),
            "ab".repeat(32)
        );
        let two = valid.clone() + &valid.replace("#1", "#2");
        for (report, found) in [("", 0), (two.as_str(), 2)] {
            let error = signer_digest(report).unwrap_err();
            assert!(matches!(error, SignerError::Count { found: count } if count == found));
        }
    }
}
