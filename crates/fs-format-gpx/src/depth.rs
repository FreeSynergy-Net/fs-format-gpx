//! Pattern: Specification – how deep the elements nest, counted in the raw bytes before the parser walks them.
//!
//! The parser (and anything that consumes its events) costs more than linear time, or stack, for deeply nested elements: the
//! `extensions` and `metadata` of a GPX file take any XML. This pass reads the bytes as a small lexer: comments, CDATA sections and
//! processing instructions are skipped whole, a quoted attribute value is skipped whole, a closing tag lowers the depth and a
//! self-closing tag does not raise it. A text the lexer mis-reads can only make the parser fail (a broken file), never nest deeper
//! than counted: the count never goes below the parser's own view of a well-formed file.

use crate::Error;

/// The position after `needle` in `bytes` from `from`, or the end of the input (an unterminated section: the parser refuses it).
fn after(bytes: &[u8], from: usize, needle: &[u8]) -> usize {
    bytes[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map_or(bytes.len(), |p| from + p + needle.len())
}

/// The position after the `>` that ends the tag starting at `from`, outside quotes; and whether the tag ended with `/>`.
fn tag_end(bytes: &[u8], from: usize) -> (usize, bool) {
    let mut at = from;
    let mut quote = None;
    while at < bytes.len() {
        let b = bytes[at];
        match (quote, b) {
            (Some(q), b) if b == q => quote = None,
            (None, b'"' | b'\'') => quote = Some(b),
            (None, b'>') => return (at + 1, at > from && bytes[at - 1] == b'/'),
            _ => {}
        }
        at += 1;
    }
    (bytes.len(), false)
}

/// Refuses a file whose elements nest deeper than `max_depth`.
///
/// # Errors
/// [`Error::TooLarge`] naming `nesting depth`.
pub(crate) fn check(bytes: &[u8], max_depth: u64) -> Result<(), Error> {
    let mut depth: u64 = 0;
    let mut at = 0;
    while let Some(offset) = bytes[at..].iter().position(|b| *b == b'<') {
        let start = at + offset;
        let rest = &bytes[start..];
        at = if rest.starts_with(b"<!--") {
            after(bytes, start + 4, b"-->")
        } else if rest.starts_with(b"<![CDATA[") {
            after(bytes, start + 9, b"]]>")
        } else if rest.starts_with(b"<?") {
            after(bytes, start + 2, b"?>")
        } else if rest.starts_with(b"<!") {
            tag_end(bytes, start + 2).0
        } else if rest.starts_with(b"</") {
            depth = depth.saturating_sub(1);
            tag_end(bytes, start + 2).0
        } else {
            let (end, self_closing) = tag_end(bytes, start + 1);
            if !self_closing {
                depth += 1;
                if depth > max_depth {
                    return Err(Error::TooLarge("nesting depth"));
                }
            }
            end
        };
    }
    Ok(())
}
