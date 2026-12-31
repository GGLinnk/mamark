use std::ffi::OsString;

use super::EnvironmentError;

/// Source of environment variables.
pub trait Environment {
    /// Raw value of a variable, absent when it is not set.
    fn lookup(&self, name: &str) -> Option<OsString>;

    /// Value of a variable that may be absent, an empty one counting as absent.
    ///
    /// GitHub Actions hands an unset variable or secret over as an empty text.
    ///
    /// # Errors
    ///
    /// The value is not valid Unicode.
    fn optional(&self, name: &'static str) -> Result<Option<String>, EnvironmentError> {
        self.lookup(name)
            .filter(|value| !value.is_empty())
            .map(|value| {
                // The failed conversion holds the raw value, which can be a secret: it is dropped.
                value.into_string().map_err(|_raw_value| EnvironmentError::NotUnicode { name })
            })
            .transpose()
    }

    /// Value of a variable that must be set.
    ///
    /// # Errors
    ///
    /// The variable is absent or is not valid Unicode.
    fn required(&self, name: &'static str) -> Result<String, EnvironmentError> {
        self.optional(name)?.ok_or(EnvironmentError::Missing { name })
    }
}

#[cfg(test)]
impl<const COUNT: usize> Environment for [(&str, &str); COUNT] {
    fn lookup(&self, name: &str) -> Option<OsString> {
        self.iter().find(|(key, _)| *key == name).map(|(_, value)| OsString::from(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_variable_is_an_absent_one() {
        let variables = [("SET", "value"), ("EMPTY", "")];
        assert_eq!(variables.optional("SET").unwrap().as_deref(), Some("value"));
        assert_eq!(variables.optional("EMPTY").unwrap(), None);
        let error = variables.required("EMPTY").unwrap_err();
        assert!(matches!(error, EnvironmentError::Missing { name: "EMPTY" }), "{error}");
    }
}
