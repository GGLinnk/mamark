use std::path::{Path, PathBuf};

use super::{desktop::desktop, ios::ios, sdk::sdk, web::web};
use crate::{
    environment::Environment,
    filesystem::{create_directories, lies_within, resolve},
    process::CommandRunner,
    release::{Arch, DistributionKind, PackageError, Platform},
    repository::{build_directory, build_outputs, release_outputs, site},
};

/// What to stage, from which checkout, into which directory.
pub struct PackageRequest<'paths> {
    pub kind: DistributionKind,
    pub root: &'paths Path,
    pub output: &'paths Path,
    pub platform: Platform,
    pub arch: Arch,
}

/// Stage the files of one distribution and return them.
///
/// # Errors
///
/// An expected build output is absent or ambiguous, or a file cannot be written.
pub fn package(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    request: &PackageRequest<'_>,
) -> Result<Vec<PathBuf>, PackageError> {
    let root = resolve(request.root)?;
    let output = resolve(request.output)?;
    for archived in [build_outputs(&root), site(&root)] {
        refuse_inside(&output, &archived)?;
    }
    // Cargo is asked for its build folder by the distributions that take files from it only.
    let release = || -> Result<PathBuf, PackageError> {
        let built = build_directory(runner, environment, &root)?;
        refuse_inside(&output, &built)?;
        Ok(release_outputs(&built))
    };
    match request.kind {
        DistributionKind::Sdk => {
            let release = release()?;
            create_directories(&output)?;
            sdk(&root, &release, &output, request.platform, request.arch)
        }
        DistributionKind::Desktop => {
            let release = release()?;
            create_directories(&output)?;
            desktop(&release, &output, request.platform, request.arch)
        }
        DistributionKind::Web => {
            create_directories(&output)?;
            web(&root, &output)
        }
        DistributionKind::Ios => {
            create_directories(&output)?;
            ios(&root, &output, request.arch)
        }
    }
}

fn refuse_inside(output: &Path, archived: &Path) -> Result<(), PackageError> {
    if lies_within(output, archived)? {
        return Err(PackageError::OutputInsideArchivedTree);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use flate2::read::GzDecoder;

    use super::*;
    use crate::{
        process::ScriptedRunner,
        release::{AssetError, asset::copy_asset},
    };

    fn request<'paths>(
        kind: DistributionKind,
        root: &'paths Path,
        output: &'paths Path,
        platform: Platform,
    ) -> PackageRequest<'paths> {
        PackageRequest { kind, root, output, platform, arch: Arch::X64 }
    }

    /// Package with a Cargo that builds into the given folder.
    fn package_built_in(
        build_directory: &Path,
        request: &PackageRequest<'_>,
    ) -> Result<Vec<PathBuf>, PackageError> {
        let answer = serde_json::json!({ "target_directory": build_directory });
        let runner = ScriptedRunner::new([ScriptedRunner::succeeding(answer.to_string())]);
        let environment: [(&str, &str); 0] = [];
        package(&runner, &environment, request)
    }

    /// Package with a Cargo that is not configured otherwise.
    fn staged(request: &PackageRequest<'_>) -> Result<Vec<PathBuf>, PackageError> {
        package_built_in(&request.root.join("target"), request)
    }

    /// Denies everyone the listing of a folder until dropped.
    #[cfg(windows)]
    struct UnlistedFolder<'folder>(&'folder Path);

    #[cfg(windows)]
    impl<'folder> UnlistedFolder<'folder> {
        /// The group every account belongs to, by its identifier in any language of Windows.
        const EVERYONE: &'static str = "*S-1-1-0";

        fn deny(folder: &'folder Path) -> Self {
            assert!(Self::access(folder, &["/deny", &format!("{}:(RD)", Self::EVERYONE)]));
            assert!(fs::read_dir(folder).is_err(), "the listing of the folder must be denied");
            Self(folder)
        }

        fn access(folder: &Path, change: &[&str]) -> bool {
            let mut command = std::process::Command::new("icacls");
            command.arg(folder).args(change).output().is_ok_and(|output| output.status.success())
        }
    }

    #[cfg(windows)]
    impl Drop for UnlistedFolder<'_> {
        fn drop(&mut self) {
            Self::access(self.0, &["/remove:d", Self::EVERYONE]);
        }
    }

    fn write(path: &Path, content: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    /// A web build of the application below a checkout, as small as packaging accepts.
    fn write_web_build(root: &Path) {
        let site = root.join("typescript/apps/mamark/dist");
        for part in ["index.html", "sw.js", "manifest.webmanifest", "assets/engine.wasm"] {
            write(&site.join(part), b"synthetic");
        }
    }

    fn zip_names(path: &Path) -> Vec<String> {
        let archive = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
        archive.file_names().map(|name| name.unwrap().into_owned()).collect()
    }

    /// Member names and permission bits of a gzip tar.
    fn tar_members(path: &Path) -> Vec<(String, u32)> {
        let mut archive = tar::Archive::new(GzDecoder::new(File::open(path).unwrap()));
        archive
            .entries()
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.path().unwrap().to_string_lossy().into_owned();
                (name, entry.header().mode().unwrap())
            })
            .collect()
    }

    #[test]
    fn unix_sdk_preserves_executable_bit() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let output = directory.path().join("assets");
        for name in ["mamark", "libmamark_ffi.so", "libmamark_ffi.a"] {
            write(&root.join("target/release").join(name), b"synthetic");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let executable = root.join("target/release/mamark");
            fs::set_permissions(executable, fs::Permissions::from_mode(0o755)).unwrap();
        }
        write(&root.join("rust/crates/mamark-ffi/include/mamark.h"), b"/* synthetic header */");
        write(&root.join("LICENSE"), b"MIT");
        staged(&request(DistributionKind::Sdk, &root, &output, Platform::Linux)).unwrap();
        let cli = tar_members(&output.join("mamark-cli-linux-x86_64.tar.gz"));
        let (_, mode) = cli.iter().find(|(name, _)| name == "mamark").unwrap();
        #[cfg(unix)]
        assert_eq!(*mode, 0o755);
        #[cfg(not(unix))]
        assert_ne!(*mode, 0);
        let sdk = tar_members(&output.join("mamark-sdk-linux-x86_64.tar.gz"));
        let names: Vec<_> = sdk.iter().map(|(name, _)| name.as_str()).collect();
        let expected =
            ["lib/libmamark_ffi.so", "lib/libmamark_ffi.a", "include/mamark.h", "LICENSE"];
        assert_eq!(names, expected);
    }

    #[test]
    fn a_configured_build_folder_is_the_one_packaged_from_and_never_staged_into() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let configured = directory.path().join("configured");
        for name in ["mamark", "libmamark_ffi.so", "libmamark_ffi.a"] {
            write(&configured.join("release").join(name), b"synthetic");
        }
        write(&root.join("rust/crates/mamark-ffi/include/mamark.h"), b"/* synthetic header */");
        write(&root.join("LICENSE"), b"MIT");
        let output = directory.path().join("assets");
        let sdk = request(DistributionKind::Sdk, &root, &output, Platform::Linux);
        package_built_in(&configured, &sdk).unwrap();
        assert!(output.join("mamark-sdk-linux-x86_64.tar.gz").is_file());
        let inside = configured.join("assets");
        let sdk = request(DistributionKind::Sdk, &root, &inside, Platform::Linux);
        let error = package_built_in(&configured, &sdk).unwrap_err();
        assert!(matches!(error, PackageError::OutputInsideArchivedTree), "{error}");
        assert!(!inside.exists());
    }

    #[test]
    fn missing_installer_and_name_collision_fail() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let output = directory.path().join("assets");
        let request = request(DistributionKind::Desktop, &root, &output, Platform::Windows);
        let error = staged(&request).unwrap_err();
        assert!(matches!(error, PackageError::NoInstaller { suffix: ".exe" }), "{error}");
        let first = root.join("a/file.exe");
        let second = root.join("b/file.exe");
        write(&first, b"first");
        write(&second, b"second");
        copy_asset(&first, &output, None).unwrap();
        let error = copy_asset(&second, &output, None).unwrap_err();
        assert!(matches!(error, AssetError::Duplicate { .. }), "{error}");
        assert_eq!(fs::read(output.join("file.exe")).unwrap(), b"first");
    }

    #[test]
    fn distribution_archives_have_no_dependency_on_artifact_ui() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let application = root.join("typescript/apps/mamark");
        write_web_build(&root);
        write(&application.join("src/lib/wasm/pkg/mamark_wasm_bg.wasm"), b"synthetic");
        write(&application.join("src/lib/wasm/pkg/snippets/glue.js"), b"synthetic");
        write(&application.join("src/lib/wasm/pkg/.gitignore"), b"*");
        write(&root.join("LICENSE"), b"MIT");
        let output = directory.path().join("assets");
        staged(&request(DistributionKind::Web, &root, &output, Platform::Linux)).unwrap();
        let web = zip_names(&output.join("mamark-web.zip"));
        let expected = [
            "mamark-web/assets/engine.wasm",
            "mamark-web/index.html",
            "mamark-web/manifest.webmanifest",
            "mamark-web/sw.js",
            "mamark-web/LICENSE",
        ];
        assert_eq!(web, expected);
        let library = zip_names(&output.join("mamark-web-library.zip"));
        let expected = [
            "mamark-web-library/mamark_wasm_bg.wasm",
            "mamark-web-library/snippets/glue.js",
            "mamark-web-library/LICENSE",
        ];
        assert_eq!(library, expected);
    }

    #[test]
    fn staging_inside_an_archived_directory_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        for output in [root.join("target/assets"), root.join("typescript/apps/mamark/dist/assets")]
        {
            let request = request(DistributionKind::Web, &root, &output, Platform::Linux);
            let error = staged(&request).unwrap_err();
            assert!(matches!(error, PackageError::OutputInsideArchivedTree), "{error}");
            assert!(!output.exists());
        }
    }

    /// Spellings the filesystem of Windows and macOS takes for an archived folder.
    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn no_spelling_of_an_archived_folder_escapes_the_refusal() {
        let directory = tempfile::tempdir().unwrap();
        let mut spellings = vec![
            "source/TARGET/assets",
            "SOURCE/target/assets",
            "source/typescript/apps/mamark/DIST/assets",
            "source/TypeScript/Apps/Mamark/dist",
        ];
        if cfg!(windows) {
            spellings.push("source/target./assets");
        }
        // The archived folders are refused whether or not the build has created them.
        for built in [false, true] {
            let root = directory.path().join(format!("{built}/source"));
            write(&root.join("LICENSE"), b"MIT");
            if built {
                write(&root.join("target/release/mamark"), b"synthetic");
                write(&root.join("typescript/apps/mamark/dist/index.html"), b"synthetic");
            }
            for spelling in &spellings {
                let output = directory.path().join(format!("{built}/{spelling}"));
                let request = request(DistributionKind::Web, &root, &output, Platform::Linux);
                let error = staged(&request).unwrap_err();
                assert!(
                    matches!(error, PackageError::OutputInsideArchivedTree),
                    "built={built} {spelling}: {error}"
                );
            }
            assert_eq!(root.join("target").exists(), built, "a folder was left behind");
            assert_eq!(root.join("typescript").exists(), built, "a folder was left behind");
        }
    }

    /// Windows lets an account cross a folder it may not list, and create below it.
    #[cfg(windows)]
    #[test]
    fn an_output_below_a_folder_that_cannot_be_listed_is_accepted() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        write_web_build(&root);
        write(
            &root.join("typescript/apps/mamark/src/lib/wasm/pkg/mamark_wasm_bg.wasm"),
            b"synthetic",
        );
        write(&root.join("LICENSE"), b"MIT");
        let parent = directory.path().join("unlisted");
        fs::create_dir_all(parent.join("mine")).unwrap();
        let _unlisted = UnlistedFolder::deny(&parent);
        let output = parent.join("mine/out");
        staged(&request(DistributionKind::Web, &root, &output, Platform::Linux)).unwrap();
        assert!(output.join("mamark-web.zip").is_file());
    }

    #[test]
    fn a_sibling_of_an_archived_folder_is_accepted() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        write_web_build(&root);
        write(
            &root.join("typescript/apps/mamark/src/lib/wasm/pkg/mamark_wasm_bg.wasm"),
            b"synthetic",
        );
        write(&root.join("LICENSE"), b"MIT");
        for output in
            ["targets", "typescript/apps/mamark/dist-release", "typescript/apps/mamark/assets"]
        {
            let output = root.join(output);
            let request = request(DistributionKind::Web, &root, &output, Platform::Linux);
            staged(&request).unwrap();
        }
    }

    #[test]
    fn a_frontend_built_for_the_native_application_is_refused_by_what_it_lacks() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let application = root.join("typescript/apps/mamark");
        write(&application.join("src/lib/wasm/pkg/mamark_wasm_bg.wasm"), b"synthetic");
        write(&root.join("LICENSE"), b"MIT");
        // What `tauri build` leaves, then each part of a web build added in turn.
        write(&application.join("dist/index.html"), b"<html>test</html>");
        write(&application.join("dist/assets/app.js"), b"synthetic");
        let output = directory.path().join("assets");
        let parts = [
            ("sw.js", "dist/sw.js"),
            ("manifest.webmanifest", "dist/manifest.webmanifest"),
            ("WebAssembly module of the engine", "dist/assets/engine.wasm"),
        ];
        for (missing, part) in parts {
            let request = request(DistributionKind::Web, &root, &output, Platform::Linux);
            let error = staged(&request).unwrap_err().to_string();
            assert!(error.contains(missing), "{missing}: {error}");
            assert!(!output.join("mamark-web.zip").exists());
            write(&application.join(part), b"synthetic");
        }
        staged(&request(DistributionKind::Web, &root, &output, Platform::Linux)).unwrap();
    }

    #[test]
    fn an_existing_archive_is_never_replaced() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let application = root.join("typescript/apps/mamark");
        write_web_build(&root);
        write(&application.join("src/lib/wasm/pkg/mamark_wasm_bg.wasm"), b"synthetic");
        write(&root.join("LICENSE"), b"MIT");
        let output = directory.path().join("assets");
        write(&output.join("mamark-web.zip"), b"published");
        let request = request(DistributionKind::Web, &root, &output, Platform::Linux);
        assert!(staged(&request).is_err());
        assert_eq!(fs::read(output.join("mamark-web.zip")).unwrap(), b"published");
    }

    #[test]
    fn an_ios_build_without_exactly_one_application_is_refused() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("source");
        let build = root.join("rust/apps/mamark-app/gen/apple/build");
        fs::create_dir_all(&build).unwrap();
        let count = |output: &str| {
            let output = directory.path().join(output);
            let request = request(DistributionKind::Ios, &root, &output, Platform::MacOs);
            match staged(&request).unwrap_err() {
                PackageError::IosApplicationCount { found } => found,
                other => panic!("{other}"),
            }
        };
        assert_eq!(count("none"), 0);
        write(&build.join("arm64-sim/Mamark.app/binary"), b"synthetic");
        write(&build.join("x86_64/Mamark.app/binary"), b"synthetic");
        assert_eq!(count("two"), 2);
    }

    #[test]
    fn only_the_outer_application_bundle_is_packaged() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("checkout.app/source");
        let build = root.join("rust/apps/mamark-app/gen/apple/build");
        write(&build.join("arm64-sim/Mamark.app/Plugins/Share.app/binary"), b"synthetic");
        let output = directory.path().join("assets");
        let request = request(DistributionKind::Ios, &root, &output, Platform::MacOs);
        staged(&request).unwrap();
        let members = tar_members(&output.join("mamark-ios-simulator-x86_64.tar.gz"));
        assert!(members.iter().any(|(name, _)| name.ends_with("Plugins/Share.app/binary")));
    }
}
