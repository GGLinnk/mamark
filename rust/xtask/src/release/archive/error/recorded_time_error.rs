/// A modification time that a ZIP entry cannot hold.
#[derive(Debug, thiserror::Error)]
pub enum RecordedTimeError {
    #[error("the time is outside the calendar")]
    Calendar(#[from] jiff::Error),
    #[error("the year is outside the ones ZIP holds")]
    ZipRange(#[from] zip::result::DateTimeRangeError),
}
