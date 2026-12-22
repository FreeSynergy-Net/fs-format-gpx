//! Pattern: Adapter – read a GPX file under [`Limits`] and say what it holds.

use gpx::Gpx;

use crate::{Error, Limits};

/// What a GPX file holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Measured {
    /// Tracks.
    pub tracks: u64,
    /// Track segments of all tracks.
    pub segments: u64,
    /// Routes.
    pub routes: u64,
    /// Waypoints.
    pub waypoints: u64,
    /// Points of all segments, routes and waypoints together.
    pub points: u64,
}

/// The parsed file under the bounds; the one place that reads foreign bytes.
pub(crate) fn parse(bytes: &[u8], limits: &Limits) -> Result<(Gpx, Measured), Error> {
    let limits = limits.within_floor();
    if bytes.len() as u64 > limits.max_input_bytes {
        return Err(Error::TooLarge("input bytes"));
    }
    crate::scan::scan(bytes, &limits)?;
    let file = gpx::read(bytes).map_err(|_| Error::Broken)?;
    let count = |n: usize| n as u64;
    let segments = file
        .tracks
        .iter()
        .map(|track| count(track.segments.len()))
        .sum::<u64>();
    let measured = Measured {
        tracks: count(file.tracks.len()),
        segments,
        routes: count(file.routes.len()),
        waypoints: count(file.waypoints.len()),
        points: count(file.waypoints.len())
            + file
                .tracks
                .iter()
                .flat_map(|track| &track.segments)
                .map(|segment| count(segment.points.len()))
                .sum::<u64>()
            + file
                .routes
                .iter()
                .map(|route| count(route.points.len()))
                .sum::<u64>(),
    };
    if measured.points > limits.max_points {
        return Err(Error::TooLarge("points"));
    }
    for (parts, name) in [
        (measured.tracks, "tracks"),
        (measured.segments, "segments"),
        (measured.routes, "routes"),
        (measured.waypoints, "waypoints"),
    ] {
        if parts > limits.max_parts {
            return Err(Error::TooLarge(name));
        }
    }
    Ok((file, measured))
}

/// What the file holds, under the bounds.
///
/// # Errors
/// [`Error::TooLarge`] when a bound is reached, [`Error::Broken`] when the bytes are not a readable GPX file.
pub fn measure(bytes: &[u8], limits: &Limits) -> Result<Measured, Error> {
    parse(bytes, limits).map(|(_, measured)| measured)
}
