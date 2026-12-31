use std::fmt;

/// What a file is read as, so that a refusal names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputRole {
    Image,
    Font,
}

impl fmt::Display for InputRole {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Image => "image",
            Self::Font => "font",
        })
    }
}
