use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

use flate2::{Compression, write::GzEncoder};

use super::{ArchiveEntry, members::members};
use crate::release::{ArchiveError, constants::PERMISSION_BITS};

/// Write a gzip tar that stores symbolic links as links and keeps permission bits.
///
/// # Errors
///
/// An entry cannot be read or the archive cannot be written.
pub fn write_tarball(file: File, entries: &[ArchiveEntry]) -> Result<(), ArchiveError> {
    let mut builder = tar::Builder::new(GzEncoder::new(file, Compression::best()));
    // A macOS application bundle relies on its links; the default would copy their targets.
    builder.follow_symlinks(false);
    builder.sparse(false);
    for entry in entries {
        let failure = |path: &Path| {
            let path = path.to_path_buf();
            move |source: io::Error| ArchiveError::Entry { path, source }
        };
        let metadata = fs::symlink_metadata(&entry.source).map_err(failure(&entry.source))?;
        // A link is stored as itself, so only a real directory is descended into.
        for (source, name) in members(entry, metadata.is_dir())? {
            append(&mut builder, &source, &name).map_err(failure(&source))?;
        }
    }
    builder.into_inner().and_then(GzEncoder::finish).map_err(ArchiveError::Finish)?;
    Ok(())
}

/// Add one file, directory or link, its mode field holding permission bits only.
fn append<W: Write>(builder: &mut tar::Builder<W>, source: &Path, name: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    let mut header = tar::Header::new_gnu();
    header.set_metadata_in_mode(&metadata, tar::HeaderMode::Complete);
    // On Unix the crate copies the file type bits of the mode along.
    header.set_mode(header.mode()? & PERMISSION_BITS);
    if metadata.is_symlink() {
        builder.append_link(&mut header, name, fs::read_link(source)?)
    } else if metadata.is_dir() {
        builder.append_data(&mut header, name, io::empty())
    } else if metadata.is_file() {
        builder.append_data(&mut header, name, File::open(source)?)
    } else {
        builder.append_path_with_name(source, name)
    }
}

#[cfg(test)]
mod tests {
    use flate2::read::GzDecoder;

    use super::*;

    fn members(path: &Path) -> Vec<(String, tar::EntryType, Option<String>, u32)> {
        let mut archive = tar::Archive::new(GzDecoder::new(File::open(path).unwrap()));
        archive
            .entries()
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.path().unwrap().to_string_lossy().into_owned();
                let link = entry.link_name().unwrap();
                let link = link.map(|link| link.to_string_lossy().into_owned());
                let header = entry.header();
                (name, header.entry_type(), link, header.mode().unwrap())
            })
            .collect()
    }

    #[test]
    fn a_directory_is_stored_with_its_content_in_name_order() {
        let directory = tempfile::tempdir().unwrap();
        let bundle = directory.path().join("Mamark.app");
        fs::create_dir_all(bundle.join("Contents")).unwrap();
        fs::write(bundle.join("Contents/b"), b"b").unwrap();
        fs::write(bundle.join("Contents/a"), b"a").unwrap();
        let destination = directory.path().join("bundle.tar.gz");
        let entries = [ArchiveEntry::new(&bundle, "Mamark.app")];
        write_tarball(File::create(&destination).unwrap(), &entries).unwrap();
        let names: Vec<_> = members(&destination)
            .into_iter()
            .map(|(name, ..)| name.trim_end_matches('/').to_owned())
            .collect();
        let expected =
            ["Mamark.app", "Mamark.app/Contents", "Mamark.app/Contents/a", "Mamark.app/Contents/b"];
        assert_eq!(names, expected);
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_and_permission_bits_survive() {
        use std::os::unix::fs::{PermissionsExt, symlink};

        let directory = tempfile::tempdir().unwrap();
        let bundle = directory.path().join("Mamark.app");
        fs::create_dir_all(bundle.join("Versions/A")).unwrap();
        let executable = bundle.join("Versions/A/mamark");
        fs::write(&executable, b"synthetic").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
        symlink("A", bundle.join("Versions/Current")).unwrap();
        let destination = directory.path().join("bundle.tar.gz");
        let entries = [ArchiveEntry::new(&bundle, "Mamark.app")];
        write_tarball(File::create(&destination).unwrap(), &entries).unwrap();
        let members = members(&destination);
        let member = |name: &str| members.iter().find(|member| member.0 == name).unwrap();
        let link = member("Mamark.app/Versions/Current");
        assert_eq!((link.1, link.2.as_deref()), (tar::EntryType::Symlink, Some("A")));
        assert_eq!(member("Mamark.app/Versions/A/mamark").3, 0o755);
        assert!(!members.iter().any(|member| member.0.starts_with("Mamark.app/Versions/Current/")));
    }
}
