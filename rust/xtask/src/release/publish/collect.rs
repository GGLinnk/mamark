use std::{
    io::Write,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{
    digest::Sha256Digest,
    filesystem::{FilesystemError, create_directories, create_new, file_name, read_directory},
    github::{CommitSha, is_decimal},
    json::{Layout, document},
    release::{
        AssetError, CollectError,
        asset::copy_asset,
        constants::{
            ARTIFACT_PREFIX, ASSET_NAME, CHECKSUMS_FILE, MANIFEST_FILE, PRIVATE_KEY_EXTENSIONS,
        },
    },
};

/// Content of the release manifest.
#[derive(Serialize)]
struct Manifest<'release> {
    commit: &'release str,
    workflow_run: u64,
    suite: &'release str,
    assets: Vec<ManifestAsset>,
}

/// One published file of the manifest.
#[derive(Serialize)]
struct ManifestAsset {
    file: String,
    sha256: Sha256Digest,
}

/// Gather the files of every distribution artifact with their manifest and checksums.
///
/// Returns every file of the staging directory, in name order.
///
/// # Errors
///
/// The provenance is invalid, the staging directory is used, or an artifact is not publishable.
pub fn collect(
    artifacts: &Path,
    output: &Path,
    commit: &str,
    run_id: &str,
    suite: &str,
) -> Result<Vec<PathBuf>, CollectError> {
    let commit = CommitSha::parse(commit)?;
    if !is_decimal(run_id) {
        return Err(CollectError::RunId);
    }
    let run_id = run_id.parse().map_err(CollectError::RunIdOutOfRange)?;
    create_directories(output)?;
    if !read_directory(output)?.is_empty() {
        return Err(CollectError::OutputNotEmpty);
    }
    let mut payloads = Vec::new();
    for folder in distributions(artifacts)? {
        if folder.is_symlink() {
            return Err(CollectError::ArtifactLink { path: folder });
        }
        if !folder.is_dir() {
            return Err(CollectError::ArtifactNotADirectory { path: folder });
        }
        for asset in read_directory(&folder)? {
            payloads.push(stage_asset(&asset, output)?);
        }
    }
    if payloads.is_empty() {
        return Err(CollectError::NoAssets);
    }
    let assets = payloads
        .iter()
        .map(|path| {
            Ok(ManifestAsset { file: file_name(path), sha256: Sha256Digest::of_file(path)? })
        })
        .collect::<Result<Vec<_>, FilesystemError>>()?;
    let manifest = Manifest { commit: commit.as_str(), workflow_run: run_id, suite, assets };
    let manifest = document(&manifest, Layout::Indented).map_err(CollectError::Encode)?;
    write_generated(&output.join(MANIFEST_FILE), &manifest)?;
    let mut checksums = String::new();
    for path in read_directory(output)? {
        let digest = Sha256Digest::of_file(&path)?;
        checksums.push_str(&format!("{digest}  {}\n", file_name(&path)));
    }
    write_generated(&output.join(CHECKSUMS_FILE), checksums.as_bytes())?;
    Ok(read_directory(output)?)
}

/// Distribution artifact folders of the download directory, none when it is absent.
fn distributions(artifacts: &Path) -> Result<Vec<PathBuf>, CollectError> {
    if !artifacts.is_dir() {
        return Ok(Vec::new());
    }
    let mut folders = read_directory(artifacts)?;
    folders.retain(|path| file_name(path).starts_with(ARTIFACT_PREFIX));
    Ok(folders)
}

/// Copy one artifact file into the release, refusing anything that must not be published.
fn stage_asset(asset: &Path, output: &Path) -> Result<PathBuf, CollectError> {
    if asset.is_symlink() {
        return Err(CollectError::AssetLink { path: asset.to_path_buf() });
    }
    if !asset.is_file() {
        return Err(CollectError::NotFlat { path: asset.to_path_buf() });
    }
    let name = file_name(asset);
    if !ASSET_NAME.is_match(&name) {
        return Err(CollectError::UnsafeName { name });
    }
    let is_private_key = asset.extension().is_some_and(|extension| {
        let extension = extension.to_string_lossy().to_lowercase();
        PRIVATE_KEY_EXTENSIONS.contains(&extension.as_str())
    });
    if is_private_key {
        return Err(CollectError::PrivateKey { name });
    }
    Ok(copy_asset(asset, output, None)?)
}

/// Write a file of the release itself, which an artifact of the same name must not stand for.
fn write_generated(path: &Path, content: &[u8]) -> Result<(), CollectError> {
    let mut file = create_new(path).map_err(|error| match error {
        FilesystemError::AlreadyExists { path } => AssetError::Duplicate { path }.into(),
        other => CollectError::from(other),
    })?;
    file.write_all(content)
        .map_err(|source| FilesystemError::Write { path: path.to_path_buf(), source }.into())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::filesystem::{link_directory, link_file};

    fn artifact(root: &Path, folder: &str, file: &str, content: &[u8]) -> PathBuf {
        let folder = root.join("artifacts").join(folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(file);
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn manifest_hashes_match_and_empty_release_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let commit = "a".repeat(40);
        let empty = collect(&root.join("empty"), &root.join("empty-out"), &commit, "123", "web");
        assert!(matches!(empty.unwrap_err(), CollectError::NoAssets));
        artifact(root, "mamark-release-web", "mamark-web.zip", b"synthetic-zip");
        let output = root.join("release");
        let files = collect(&root.join("artifacts"), &output, &commit, "123", "web").unwrap();
        let names: Vec<_> = files.iter().map(|path| file_name(path)).collect();
        assert_eq!(names, ["SHA256SUMS", "mamark-web.zip", "release.json"]);
        let digest = Sha256Digest::of(b"synthetic-zip");
        let expected = format!(
            "{{\n  \"commit\": \"{commit}\",\n  \"workflow_run\": 123,\n  \"suite\": \"web\",\n  \
             \"assets\": [\n    {{\n      \"file\": \"mamark-web.zip\",\n      \
             \"sha256\": \"{digest}\"\n    }}\n  ]\n}}\n"
        );
        assert_eq!(fs::read_to_string(output.join("release.json")).unwrap(), expected);
        let checksums = fs::read_to_string(output.join("SHA256SUMS")).unwrap();
        assert_eq!(checksums.lines().count(), 2);
        for line in checksums.lines() {
            let (value, file) = line.split_once("  ").unwrap();
            assert_eq!(value, Sha256Digest::of_file(&output.join(file)).unwrap().to_string());
        }
    }

    #[test]
    fn private_keys_and_duplicate_names_are_not_published() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let artifacts = root.join("artifacts");
        let commit = "a".repeat(40);
        let gather = |output: &str| {
            collect(&artifacts, &root.join(output), &commit, "1", "full").unwrap_err()
        };
        let key = artifact(root, "mamark-release-a", "private.KeyStore", b"not-a-real-key");
        assert!(matches!(gather("out1"), CollectError::PrivateKey { .. }));
        fs::remove_file(key).unwrap();
        artifact(root, "mamark-release-a", "duplicate.apk", b"test");
        artifact(root, "mamark-release-b", "duplicate.apk", b"test");
        assert!(matches!(gather("out2"), CollectError::Asset(AssetError::Duplicate { .. })));
    }

    #[test]
    fn unsafe_names_nested_folders_and_reserved_names_are_refused() {
        let directory = tempfile::tempdir().unwrap();
        let commit = "a".repeat(40);
        let gather = |folder: &str, file: &str| {
            let root = directory.path().join(folder);
            artifact(&root, "mamark-release-web", file, b"test");
            collect(&root.join("artifacts"), &root.join("out"), &commit, "1", "web").unwrap_err()
        };
        assert!(matches!(gather("hidden", ".env"), CollectError::UnsafeName { .. }));
        assert!(matches!(gather("spaced", "a b.zip"), CollectError::UnsafeName { .. }));
        for reserved in [MANIFEST_FILE, CHECKSUMS_FILE] {
            let error = gather(reserved, reserved);
            assert!(matches!(error, CollectError::Asset(AssetError::Duplicate { .. })), "{error}");
        }
        fs::create_dir_all(directory.path().join("nested/artifacts/mamark-release-web/inner"))
            .unwrap();
        let root = directory.path().join("nested");
        let error = collect(&root.join("artifacts"), &root.join("out"), &commit, "1", "web");
        assert!(matches!(error.unwrap_err(), CollectError::NotFlat { .. }));
    }

    #[test]
    fn a_symbolic_link_is_never_published() {
        let directory = tempfile::tempdir().unwrap();
        let commit = "a".repeat(40);
        let gather = |name: &str| {
            let root = directory.path().join(name);
            collect(&root.join("artifacts"), &root.join("out"), &commit, "1", "web").unwrap_err()
        };
        // Outside the downloads lies what a link would pull into the release.
        let secret = directory.path().join("secret.txt");
        fs::write(&secret, b"not for publication").unwrap();
        let folder = directory.path().join("asset/artifacts/mamark-release-web");
        fs::create_dir_all(&folder).unwrap();
        link_file(&secret, &folder.join("web.zip"));
        let error = gather("asset");
        assert!(matches!(error, CollectError::AssetLink { .. }), "{error}");

        let elsewhere = directory.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        fs::write(elsewhere.join("web.zip"), b"not for publication").unwrap();
        fs::create_dir_all(directory.path().join("folder/artifacts")).unwrap();
        link_directory(&elsewhere, &directory.path().join("folder/artifacts/mamark-release-web"));
        let error = gather("folder");
        assert!(matches!(error, CollectError::ArtifactLink { .. }), "{error}");
    }

    #[test]
    fn a_file_named_like_an_artifact_is_not_a_distribution() {
        let directory = tempfile::tempdir().unwrap();
        let artifacts = directory.path().join("artifacts");
        fs::create_dir_all(&artifacts).unwrap();
        fs::write(artifacts.join("mamark-release-web"), b"synthetic").unwrap();
        let commit = "a".repeat(40);
        let output = directory.path().join("release");
        let error = collect(&artifacts, &output, &commit, "1", "web").unwrap_err();
        assert!(matches!(error, CollectError::ArtifactNotADirectory { .. }), "{error}");
    }

    #[test]
    fn invalid_provenance_and_a_used_directory_are_refused() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let output = root.join("out");
        let commit = "a".repeat(40);
        let gather = |commit: &str, run_id: &str| {
            collect(&root.join("artifacts"), &output, commit, run_id, "web").unwrap_err()
        };
        assert!(matches!(gather("main", "1"), CollectError::Commit(_)));
        for run_id in ["", "+1", "1a", "-1"] {
            assert!(matches!(gather(&commit, run_id), CollectError::RunId), "{run_id}");
        }
        let beyond = "9".repeat(30);
        assert!(matches!(gather(&commit, &beyond), CollectError::RunIdOutOfRange(_)));
        artifact(root, "mamark-release-web", "web.zip", b"test");
        fs::create_dir_all(&output).unwrap();
        fs::write(output.join("leftover"), b"").unwrap();
        assert!(matches!(gather(&commit, "1"), CollectError::OutputNotEmpty));
    }
}
