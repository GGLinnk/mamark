use std::path::{Path, PathBuf};

use crate::{
    environment::Environment,
    filesystem::{remove_file, resolve, try_exists},
    process::CommandRunner,
    release::{PackageError, constants::TARGET_TRIPLE_VARIABLE},
    repository::{PROFILES, SDK_LIBRARY, build_directory},
};

/// Remove the C SDK library from the folders an installer of the application is assembled from.
///
/// The MSI bundler of Tauri takes every DLL beside the application, whoever built it.
/// Cargo keeps the built library apart, and the next build of the SDK puts this copy back.
///
/// Returns the files removed.
///
/// # Errors
///
/// Cargo cannot name its build folder, or a file cannot be removed.
pub fn prepare_bundle(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    root: &Path,
) -> Result<Vec<PathBuf>, PackageError> {
    let built = build_directory(runner, environment, &resolve(root)?)?;
    // A build for a stated target has its folders one level down.
    let target = environment.optional(TARGET_TRIPLE_VARIABLE)?;
    let folders = [Some(built.clone()), target.map(|triple| built.join(triple))];
    let mut removed = Vec::new();
    for folder in folders.into_iter().flatten() {
        for profile in PROFILES {
            let library = folder.join(profile).join(format!("{SDK_LIBRARY}.dll"));
            if try_exists(&library)? {
                remove_file(&library)?;
                removed.push(library);
            }
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::process::ScriptedRunner;
    use crate::repository::{LICENSE, this_checkout};

    #[test]
    fn only_the_sdk_library_leaves_the_folders_of_the_application() {
        let directory = tempfile::tempdir().unwrap();
        let built = directory.path().join("built");
        let files = [
            "release/mamark_ffi.dll",
            "release/WebView2Loader.dll",
            "release/mamark-app.exe",
            "debug/mamark_ffi.dll",
            "x86_64-pc-windows-msvc/release/mamark_ffi.dll",
        ];
        for file in files {
            let file = built.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"synthetic").unwrap();
        }
        let answer = serde_json::json!({ "target_directory": built });
        let runner = ScriptedRunner::new([ScriptedRunner::succeeding(answer.to_string())]);
        let environment = [(TARGET_TRIPLE_VARIABLE, "x86_64-pc-windows-msvc")];
        let removed = prepare_bundle(&runner, &environment, directory.path()).unwrap();
        assert_eq!(removed.len(), 3);
        let left: Vec<_> = files.iter().filter(|file| built.join(file).exists()).collect();
        assert_eq!(left, [&"release/WebView2Loader.dll", &"release/mamark-app.exe"]);
    }

    #[test]
    fn the_application_bundles_the_licence_of_the_checkout() {
        let configuration = include_str!("../../../../apps/mamark-app/tauri.conf.json");
        let configuration: serde_json::Value = serde_json::from_str(configuration).unwrap();
        // A resource goes into every installer and application bundle, mobile ones included.
        let resources = configuration["bundle"]["resources"].as_object();
        let (source, _) = resources
            .into_iter()
            .flatten()
            .find(|(_, target)| *target == LICENSE)
            .expect("no bundle resource is named after the licence");
        // Tauri reads the paths of its configuration from the folder of the native application.
        let root = this_checkout();
        let bundled = std::fs::read(root.join("rust/apps/mamark-app").join(source)).unwrap();
        assert_eq!(bundled, std::fs::read(root.join(LICENSE)).unwrap());
    }

    #[test]
    fn the_application_prepares_its_bundles_with_this_command() {
        let configuration = include_str!("../../../../apps/mamark-app/tauri.conf.json");
        let configuration: serde_json::Value = serde_json::from_str(configuration).unwrap();
        let hook = &configuration["build"]["beforeBundleCommand"];
        // Tauri reads the folder of a hook from the application, three levels below the root.
        assert_eq!(hook["script"], "cargo xtask release prepare-bundle --root .");
        assert_eq!(hook["cwd"], "../../..");
    }
}
