//! Pattern: Specification – what the raw bytes of a GPX file already say, before the parser allocates anything.
//!
//! One pass over the bytes counts the opening tags that make points and parts. It may overcount (a tag name in a comment or a CDATA
//! section counts too) and never undercounts a name the parser would read: a namespace prefix is skipped. A file the scan refuses is
//! never handed to the parser, so memory is bounded by the input size AND by the limits, not by the parser's tree.

use crate::{Error, Limits};

/// The counts of the raw scan.
#[derive(Default)]
struct Counts {
    points: u64,
    tracks: u64,
    segments: u64,
    routes: u64,
    waypoints: u64,
}

/// The local name of the tag that starts at `rest` (the bytes after `<`): up to white space, `>` or `/`, without a namespace prefix.
fn local_name(rest: &[u8]) -> &[u8] {
    let end = rest
        .iter()
        .position(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/')
        .unwrap_or(rest.len());
    let name = &rest[..end];
    name.iter()
        .rposition(|b| *b == b':')
        .map_or(name, |colon| &name[colon + 1..])
}

/// Refuse a document type declaration (entities can multiply the text) and count points and parts, before anything is parsed.
///
/// # Errors
/// [`Error::Refused`] for a `<!DOCTYPE` or `<!ENTITY`, [`Error::TooLarge`] naming the bound a count is over.
pub(crate) fn scan(bytes: &[u8], limits: &Limits) -> Result<(), Error> {
    let mut counts = Counts::default();
    let mut at = 0;
    while let Some(offset) = bytes[at..].iter().position(|b| *b == b'<') {
        let rest = &bytes[at + offset + 1..];
        if rest.len() >= 8
            && (rest[..8].eq_ignore_ascii_case(b"!DOCTYPE")
                || rest[..7].eq_ignore_ascii_case(b"!ENTITY"))
        {
            return Err(Error::Refused("a document type declaration"));
        }
        match local_name(rest) {
            b"trkpt" | b"rtept" => counts.points += 1,
            b"wpt" => {
                counts.points += 1;
                counts.waypoints += 1;
            }
            b"trk" => counts.tracks += 1,
            b"trkseg" => counts.segments += 1,
            b"rte" => counts.routes += 1,
            _ => {}
        }
        at += offset + 1;
    }
    if counts.points > limits.max_points {
        return Err(Error::TooLarge("points"));
    }
    for (count, name) in [
        (counts.tracks, "tracks"),
        (counts.segments, "segments"),
        (counts.routes, "routes"),
        (counts.waypoints, "waypoints"),
    ] {
        if count > limits.max_parts {
            return Err(Error::TooLarge(name));
        }
    }
    Ok(())
}
