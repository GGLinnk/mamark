use super::{PinError, constants::PIN};
use crate::{digest::Sha256Digest, environment::Environment};

/// Certificate digest the repository pins, as the environment of a step gives it.
///
/// # Errors
///
/// The pin is absent or is not a SHA-256 fingerprint.
pub fn pinned_certificate(environment: &dyn Environment) -> Result<Sha256Digest, PinError> {
    let pin = environment.required(PIN)?;
    Ok(Sha256Digest::parse_fingerprint(&pin)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::EnvironmentError;

    #[test]
    fn an_unset_pin_is_told_apart_from_a_wrong_one() {
        let unset = pinned_certificate(&[]).unwrap_err();
        let empty = pinned_certificate(&[(PIN, "")]).unwrap_err();
        for error in [unset, empty] {
            let missing = PinError::Environment(EnvironmentError::Missing { name: PIN });
            assert_eq!(error.to_string(), missing.to_string());
        }
        let wrong = pinned_certificate(&[(PIN, "0a")]).unwrap_err();
        assert!(matches!(wrong, PinError::Fingerprint(_)), "{wrong}");
    }
}
