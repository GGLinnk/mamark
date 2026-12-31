use super::error::RefusedName;
use crate::constants::{
    FOLDER_SEPARATORS, MAX_PROPOSED_NAME_BYTES, PNG_SUFFIX, PROPOSED_FILE_NAME,
    RESERVED_NAME_CHARACTERS,
};
use mamark_request::FILE_NAME_HEADER;
use percent_encoding::percent_decode;
use tauri::http::{HeaderMap, HeaderValue};

/// The file name the save dialog proposes: the one the request names, when it is a plain PNG name.
///
/// A name that is refused is replaced by the default one, and never logged: it can name a document.
pub(super) fn proposed_file_name(headers: &HeaderMap) -> String {
    let Some(header) = headers.get(FILE_NAME_HEADER) else {
        return PROPOSED_FILE_NAME.to_owned();
    };
    plain_png_name(header).unwrap_or_else(|cause| {
        tracing::warn!(%cause, "the proposed file name is refused, the default one is proposed");
        PROPOSED_FILE_NAME.to_owned()
    })
}

/// The PNG file name a header carries, percent-encoded UTF-8 with no folder in it.
fn plain_png_name(header: &HeaderValue) -> Result<String, RefusedName> {
    let name = percent_decode(header.as_bytes()).decode_utf8().map_err(RefusedName::Encoding)?;
    if name.len() > MAX_PROPOSED_NAME_BYTES {
        return Err(RefusedName::TooLong { bytes: name.len(), maximum: MAX_PROPOSED_NAME_BYTES });
    }
    if !name.ends_with(PNG_SUFFIX) {
        return Err(RefusedName::NotPng);
    }
    if name.len() == PNG_SUFFIX.len() {
        return Err(RefusedName::SuffixAlone);
    }
    if name.contains(FOLDER_SEPARATORS) {
        return Err(RefusedName::Separator);
    }
    if name.contains(char::is_control) {
        return Err(RefusedName::ControlCharacter);
    }
    if name.contains(RESERVED_NAME_CHARACTERS) {
        return Err(RefusedName::ReservedCharacter);
    }
    Ok(name.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proposed(header: &str) -> String {
        let mut headers = HeaderMap::new();
        headers.insert(FILE_NAME_HEADER, header.parse().unwrap());
        proposed_file_name(&headers)
    }

    #[test]
    fn the_name_of_the_request_is_proposed() {
        assert_eq!(proposed("mamark-document.png"), "mamark-document.png");
        assert_eq!(proposed("mamark-pi%C3%A8ce_%E6%97%A5.png"), "mamark-pièce_日.png");
    }

    #[test]
    fn a_name_is_bounded_in_bytes_whatever_its_characters() {
        // Linux and Android file systems accept 255 bytes in one name.
        let encoded = |name: &str| name.replace('é', "%C3%A9");
        let longest = format!("{}a.png", "é".repeat(125));
        assert_eq!(longest.len(), 255);
        assert_eq!(proposed(&encoded(&longest)), longest);
        let longer = format!("{}.png", "é".repeat(126));
        assert_eq!(proposed(&encoded(&longer)), PROPOSED_FILE_NAME);
    }

    #[test]
    fn anything_but_a_plain_png_name_gives_the_default_one() {
        let too_long = format!("{}.png", "a".repeat(MAX_PROPOSED_NAME_BYTES));
        for (header, cause) in [
            ("..%2Fmamark.png", "folder separator"),
            ("..%5Cmamark.png", "folder separator"),
            ("C%3Amamark.png", "a file system refuses"),
            ("mamark%00.png", "control character"),
            ("mamark.exe", "PNG suffix"),
            (".png", "suffix alone"),
            ("%FF.png", "UTF-8"),
            (too_long.as_str(), "bytes"),
        ] {
            assert_eq!(proposed(header), PROPOSED_FILE_NAME, "{header}");
            let refused = plain_png_name(&header.parse().unwrap()).unwrap_err().to_string();
            assert!(refused.contains(cause), "{header}: {refused}");
        }
        assert_eq!(proposed_file_name(&HeaderMap::new()), PROPOSED_FILE_NAME);
    }
}
