//! Pattern: Adapter – GPX bytes (untrusted foreign input) go in, a bounded count or the same file re-written as plain GPX 1.1 comes out.
//!
//! The core is plain functions, independent of any format trait: [`measure`] reads what the file HOLDS (tracks, segments, routes,
//! waypoints, points) and [`rewrite`] writes it again without anything this package does not understand. The trait impl of the format
//! family is a thin wrapper over these two and comes with the released format trait (card in CHECKLIST.md).
//!
//! The parser is foreign code (`gpx`, MIT) used unchanged. Every bound of [`Limits`] is checked: the input size and a raw scan of the opening tags (points, parts,
//! a document type declaration) BEFORE it is parsed, so the parser's tree never grows beyond the limits; the counts are checked again
//! on what was parsed.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod depth;
mod error;
mod limits;
mod measure;
mod rewrite;
mod scan;

pub use error::Error;
pub use limits::{Floor, Limits};
pub use measure::{Measured, measure};
pub use rewrite::rewrite;
