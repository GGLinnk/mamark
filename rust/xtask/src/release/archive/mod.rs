//! Download archives: ZIP for Windows and the web, gzip tar where permissions matter.

mod archive_entry;
mod archive_format;
mod error;
mod members;
mod tarball;
mod write_archive;
mod zip_bundle;

pub use archive_entry::ArchiveEntry;
pub use archive_format::ArchiveFormat;
pub use error::ArchiveError;
pub use write_archive::write_archive;
