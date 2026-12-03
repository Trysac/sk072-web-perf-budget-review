//! The crate error type.

use std::fmt;

/// Longest input excerpt kept in an error message.
const MAX_MESSAGE_CHARS: usize = 200;

pub(crate) fn clip(text: &str) -> String {
    text.chars().take(MAX_MESSAGE_CHARS).collect()
}

/// Why an operation failed. Every variant has a stable machine-readable [`Error::code`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Bad command line (`usage`).
    Usage(String),
    /// The text is not valid JSON (`invalid_json`).
    Json(String),
    /// The JSON is valid but is not a usable report or budget (`invalid_input`).
    Input(String),
    /// A file could not be read (`io`).
    Io(String),
    /// An input is larger than the size limit (`too_large`).
    TooLarge(String),
}

impl Error {
    /// Stable machine-readable code of the error.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "usage",
            Self::Json(_) => "invalid_json",
            Self::Input(_) => "invalid_input",
            Self::Io(_) => "io",
            Self::TooLarge(_) => "too_large",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Usage(m) | Self::Json(m) | Self::Input(m) | Self::Io(m) | Self::TooLarge(m)) =
            self;
        f.write_str(&clip(m))
    }
}

impl std::error::Error for Error {}
