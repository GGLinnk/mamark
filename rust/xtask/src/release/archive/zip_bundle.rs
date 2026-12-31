use std::{
    fs::{File, Metadata},
    io,
    path::Path,
    time::SystemTime,
};

use jiff::{Timestamp, tz::TimeZone};
use zip::{CompressionMethod, DateTime, ZipWriter, write::SimpleFileOptions};

use super::{ArchiveEntry, error::RecordedTimeError, members::members};
use crate::{filesystem::FilesystemError, release::ArchiveError};

/// Write a deflated ZIP holding the files of every entry, directories themselves left out.
///
/// # Errors
///
/// An entry cannot be read or the archive cannot be written.
pub fn write_zip(file: File, entries: &[ArchiveEntry]) -> Result<(), ArchiveError> {
    let mut writer = ZipWriter::new(file);
    for entry in entries {
        // Directories are left out, and a link is followed to the file it leads to.
        for (source, name) in members(entry, entry.source.is_dir())? {
            if source.is_file() {
                let parts: Vec<_> =
                    name.components().map(|part| part.as_os_str().to_string_lossy()).collect();
                add_file(&mut writer, &source, &parts.join("/"))?;
            }
        }
    }
    writer.finish().map_err(ArchiveError::FinishZip)?;
    Ok(())
}

fn add_file(writer: &mut ZipWriter<File>, path: &Path, name: &str) -> Result<(), ArchiveError> {
    let reading = |source| FilesystemError::Read { path: path.to_path_buf(), source };
    let mut content = File::open(path).map_err(reading)?;
    let metadata = content.metadata().map_err(reading)?;
    writer
        .start_file(name, options(path, &metadata)?)
        .map_err(|source| ArchiveError::ZipEntry { path: path.to_path_buf(), source })?;
    io::copy(&mut content, writer)
        .map_err(|source| ArchiveError::Entry { path: path.to_path_buf(), source })?;
    Ok(())
}

fn options(path: &Path, metadata: &Metadata) -> Result<SimpleFileOptions, ArchiveError> {
    let modified = metadata
        .modified()
        .map_err(|source| FilesystemError::Inspect { path: path.to_path_buf(), source })?;
    let modified = recorded_time(modified, &TimeZone::system())
        .map_err(|source| ArchiveError::Timestamp { path: path.to_path_buf(), source })?;
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(modified)
        .large_file(metadata.len() >= u64::from(u32::MAX));
    #[cfg(unix)]
    let options =
        options.unix_permissions(std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()));
    Ok(options)
}

/// Time a ZIP entry records, the local time of the zone without the zone itself.
///
/// # Errors
///
/// The instant is outside the calendar, or outside the years ZIP can hold.
fn recorded_time(instant: SystemTime, zone: &TimeZone) -> Result<DateTime, RecordedTimeError> {
    let instant = Timestamp::try_from(instant)?;
    Ok(DateTime::try_from(zone.to_datetime(instant))?)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use jiff::tz::Offset;

    use super::*;

    #[test]
    fn an_entry_records_local_time_and_refuses_what_zip_cannot_hold() {
        // 2026-03-04 05:06:08 UTC.
        let instant = UNIX_EPOCH + Duration::from_secs(1_772_600_768);
        let zone = TimeZone::fixed(Offset::constant(2));
        let recorded = recorded_time(instant, &zone).unwrap();
        let fields = (recorded.year(), recorded.month(), recorded.day());
        assert_eq!(fields, (2026, 3, 4));
        assert_eq!((recorded.hour(), recorded.minute(), recorded.second()), (7, 6, 8));
        // ZIP counts years from 1980.
        let refused = recorded_time(UNIX_EPOCH, &zone);
        assert!(matches!(refused, Err(RecordedTimeError::ZipRange(_))), "{refused:?}");
    }
}
