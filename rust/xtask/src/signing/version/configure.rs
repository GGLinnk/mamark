use std::path::Path;

use super::{
    ConfigureError, VersionCode,
    android_override::{Android, AndroidOverride, Bundle},
};
use crate::{
    environment::{Environment, RUN_ATTEMPT, RUN_NUMBER},
    filesystem::write,
    json::{Layout, document},
};

/// Write the Tauri configuration override giving this run its Android version code.
///
/// # Errors
///
/// The run variables are missing or unusable, or the file cannot be written.
pub fn write_android_config(
    environment: &dyn Environment,
    output: &Path,
) -> Result<VersionCode, ConfigureError> {
    let number = |name| {
        let text = environment.required(name)?;
        text.trim().parse::<u64>().map_err(|source| ConfigureError::NotANumber { name, source })
    };
    let code = VersionCode::from_run(number(RUN_NUMBER)?, number(RUN_ATTEMPT)?)?;
    let android = Android { version_code: code.value(), auto_increment_version_code: false };
    let content = document(&AndroidOverride { bundle: Bundle { android } }, Layout::Compact)
        .map_err(ConfigureError::Encode)?;
    write(output, content)?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_override_carries_the_code_and_disables_auto_increment() {
        let directory = tempfile::tempdir().unwrap();
        let output = directory.path().join("config.json");
        let variables = [(RUN_NUMBER, "31"), (RUN_ATTEMPT, "1")];
        let code = write_android_config(&variables, &output).unwrap();
        let content = std::fs::read_to_string(&output).unwrap();
        assert_eq!(code.to_string(), "100003101");
        assert_eq!(
            content,
            "{\"bundle\":{\"android\":{\"versionCode\":100003101,\
             \"autoIncrementVersionCode\":false}}}\n"
        );
        assert!(write_android_config(&[(RUN_NUMBER, "31")], &output).is_err());
        let unusable = [(RUN_NUMBER, "-1"), (RUN_ATTEMPT, "1")];
        assert!(write_android_config(&unusable, &output).is_err());
    }
}
