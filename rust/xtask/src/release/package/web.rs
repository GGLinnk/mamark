use std::path::{Path, PathBuf};

use crate::{
    filesystem::{file_name, read_directory, try_exists, walk},
    release::{
        PackageError,
        archive::{ArchiveEntry, ArchiveFormat, write_archive},
        asset::require,
        constants::{ENGINE_MODULE_EXTENSION, WEB_BUILD_FILES},
    },
    repository::{LICENSE, WASM_IGNORE_FILE, license, site, wasm_library},
};

/// Archive the web application and the WASM library, each with the licence.
///
/// # Errors
///
/// A build is absent, the frontend is not the web build, or an archive fails.
pub fn web(root: &Path, output: &Path) -> Result<Vec<PathBuf>, PackageError> {
    let (site, library) = (site(root), wasm_library(root));
    require(&site.join("index.html"))?;
    require_web_build(&site)?;
    require(&library.join("mamark_wasm_bg.wasm"))?;
    let archive = |name: &str, mut entries: Vec<ArchiveEntry>| {
        entries.push(ArchiveEntry::new(license(root), format!("{name}/{LICENSE}")));
        write_archive(output, name, &entries, ArchiveFormat::Zip)
    };
    let site = vec![ArchiveEntry::new(site, "mamark-web")];
    let library = read_directory(&library)?
        .into_iter()
        .filter(|path| file_name(path) != WASM_IGNORE_FILE)
        .map(|path| {
            let label = format!("mamark-web-library/{}", file_name(&path));
            ArchiveEntry::new(path, label)
        })
        .collect();
    Ok(vec![archive("mamark-web", site)?, archive("mamark-web-library", library)?])
}

/// Refuse a frontend without what only its web build holds.
///
/// The native application and the web application are built into the same folder.
fn require_web_build(site: &Path) -> Result<(), PackageError> {
    for missing in WEB_BUILD_FILES {
        if !try_exists(&site.join(missing))? {
            return Err(PackageError::NotAWebBuild { missing });
        }
    }
    let module = |path: &Path| {
        path.extension().is_some_and(|extension| extension == ENGINE_MODULE_EXTENSION)
    };
    if !walk(site)?.iter().any(|entry| module(entry.path())) {
        return Err(PackageError::NotAWebBuild { missing: "the WebAssembly module of the engine" });
    }
    Ok(())
}
