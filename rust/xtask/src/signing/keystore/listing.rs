use std::fmt;

/// A kind of entry the repository lists for its Actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listing {
    Variables,
    Secrets,
}

impl Listing {
    /// The `gh` command group that lists them.
    pub fn command(self) -> &'static str {
        match self {
            Self::Variables => "variable",
            Self::Secrets => "secret",
        }
    }
}

impl fmt::Display for Listing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.command())
    }
}
