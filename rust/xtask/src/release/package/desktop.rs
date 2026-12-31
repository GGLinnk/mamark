use std::path::{Path, PathBuf};

use crate::{
    filesystem::{file_name, read_directory, walk},
    release::{
        Arch, PackageError, Platform,
        archive::{ArchiveEntry, ArchiveFormat, write_archive},
        asset::copy_asset,
    },
};

/// Copy the installers of the Tauri bundle directory; on macOS, archive the application too.
///
/// # Errors
///
/// An installer is absent, the application is ambiguous, or a copy fails.
pub fn desktop(
    release: &Path,
    output: &Path,
    platform: Platform,
    arch: Arch,
) -> Result<Vec<PathBuf>, PackageError> {
    let target = platform.label(arch);
    let bundle = release.join("bundle");
    let entries = walk(&bundle)?;
    let mut staged = Vec::new();
    for suffix in platform.installers() {
        let mut matches = entries
            .iter()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(suffix))
            .peekable();
        if matches.peek().is_none() {
            return Err(PackageError::NoInstaller { suffix });
        }
        for installer in matches {
            let name = format!("mamark-{target}-{}", file_name(installer.path()));
            staged.push(copy_asset(installer.path(), output, Some(&name))?);
        }
    }
    if platform == Platform::MacOs {
        let applications = bundle.join("macos");
        let mut applications =
            if applications.is_dir() { read_directory(&applications)? } else { Vec::new() };
        applications.retain(|path| path.to_string_lossy().ends_with(".app"));
        let [application] = applications.as_slice() else {
            return Err(PackageError::MacApplicationCount { found: applications.len() });
        };
        let entries = [ArchiveEntry::new(application, file_name(application))];
        let name = format!("mamark-desktop-{target}");
        staged.push(write_archive(output, &name, &entries, ArchiveFormat::TarGz)?);
    }
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn installers_are_renamed_for_their_target_and_macos_adds_its_application() {
        let directory = tempfile::tempdir().unwrap();
        let release = directory.path().join("release");
        let bundle = release.join("bundle");
        fs::create_dir_all(bundle.join("dmg")).unwrap();
        fs::create_dir_all(bundle.join("macos/Mamark.app/Contents")).unwrap();
        fs::write(bundle.join("dmg/Mamark.dmg"), b"synthetic").unwrap();
        let output = directory.path().join("assets");
        fs::create_dir_all(&output).unwrap();
        let staged = desktop(&release, &output, Platform::MacOs, Arch::Arm64).unwrap();
        let names: Vec<_> = staged.iter().map(|path| path.file_name().unwrap()).collect();
        assert_eq!(names, ["mamark-macos-arm64-Mamark.dmg", "mamark-desktop-macos-arm64.tar.gz"]);
    }

    #[test]
    fn two_macos_applications_are_ambiguous() {
        let directory = tempfile::tempdir().unwrap();
        let release = directory.path().join("release");
        let bundle = release.join("bundle");
        fs::create_dir_all(bundle.join("macos/A.app")).unwrap();
        fs::create_dir_all(bundle.join("macos/B.app")).unwrap();
        fs::write(bundle.join("Mamark.dmg"), b"synthetic").unwrap();
        let output = directory.path().join("assets");
        fs::create_dir_all(&output).unwrap();
        let error = desktop(&release, &output, Platform::MacOs, Arch::X64).unwrap_err();
        assert!(matches!(error, PackageError::MacApplicationCount { found: 2 }), "{error}");
    }
}
