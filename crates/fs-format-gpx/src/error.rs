//! Pattern: Value Object – why a GPX file was not taken.

use std::fmt;

/// Why a file was not taken. Nothing is output after an error.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes are not a GPX file this package can read; one line for the person (never the parser's own text with a path or file name).
    Broken,
    /// A bound of [`crate::Limits`] was reached; names the bound.
    TooLarge(&'static str),
    /// The file uses something GPX never needs and this package never reads (names it): a document type declaration with entities.
    Refused(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken => f.write_str("not a readable GPX file"),
            Self::TooLarge(bound) => write!(f, "over the bound: {bound}"),
            Self::Refused(what) => write!(f, "refused: {what}"),
        }
    }
}

impl std::error::Error for Error {}
