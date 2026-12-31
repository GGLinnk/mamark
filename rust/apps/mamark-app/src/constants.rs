/// Exit status of an application that cannot start.
pub const STARTUP_FAILURE_STATUS: i32 = 1;
/// File name the save dialog proposes when the request names none it accepts.
pub const PROPOSED_FILE_NAME: &str = "mamark-protected.png";
/// Longest file name proposed for an export, in bytes of UTF-8.
///
/// Linux and Android file systems accept that many in one name.
pub const MAX_PROPOSED_NAME_BYTES: usize = 255;
/// Suffix of an export name.
pub const PNG_SUFFIX: &str = ".png";
/// Characters that separate the folders of a path.
pub const FOLDER_SEPARATORS: [char; 2] = ['/', '\\'];
/// Characters a file system refuses in a name.
pub const RESERVED_NAME_CHARACTERS: [char; 7] = [':', '*', '?', '"', '<', '>', '|'];
