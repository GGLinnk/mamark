use serde::Serialize;

/// How a JSON file is laid out.
#[derive(Clone, Copy)]
pub enum Layout {
    /// One line.
    Compact,
    /// One value per line, indented.
    Indented,
}

/// A value as the content of a JSON file, ended by a line feed.
///
/// # Errors
///
/// The value cannot be written as JSON.
pub fn document(value: &impl Serialize, layout: Layout) -> Result<Vec<u8>, serde_json::Error> {
    let mut content = match layout {
        Layout::Compact => serde_json::to_vec(value)?,
        Layout::Indented => serde_json::to_vec_pretty(value)?,
    };
    content.push(b'\n');
    Ok(content)
}
