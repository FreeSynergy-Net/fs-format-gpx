//! Pattern: Adapter – the same tracks, routes and waypoints written again as GPX 1.1 by the foreign writer; nothing else is carried over.

use crate::measure::parse;
use crate::{Error, Limits};

/// The file read under the bounds and written again as GPX 1.1: only what the parser understood is in the output (extensions and
/// unknown elements are not copied).
///
/// # Errors
/// [`Error::TooLarge`] / [`Error::Broken`] as [`crate::measure`]; [`Error::Broken`] too when the writer cannot write the file.
pub fn rewrite(bytes: &[u8], limits: &Limits) -> Result<Vec<u8>, Error> {
    let (mut file, _) = parse(bytes, limits)?;
    file.version = gpx::GpxVersion::Gpx11;
    let mut out = Vec::new();
    gpx::write(&file, &mut out).map_err(|_| Error::Broken)?;
    Ok(out)
}
