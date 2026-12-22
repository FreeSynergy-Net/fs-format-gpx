//! Pattern: Specification – a GPX file is measured and re-written under bounds; hostile input is refused before it costs anything.

use fs_format_gpx::{Error, Floor, Limits, measure, rewrite};

const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<gpx version="1.1" creator="test" xmlns="http://www.topografix.com/GPX/1/1">
  <wpt lat="52.5" lon="13.4"><ele>34</ele><name>Start</name></wpt>
  <rte><name>R</name><rtept lat="52.5" lon="13.4"/><rtept lat="52.6" lon="13.5"/></rte>
  <trk><name>T</name><trkseg>
    <trkpt lat="52.5" lon="13.4"><ele>34</ele><time>2026-01-01T10:00:00Z</time></trkpt>
    <trkpt lat="52.51" lon="13.41"><time>2026-01-01T10:01:00Z</time></trkpt>
    <trkpt lat="52.52" lon="13.42"/>
  </trkseg><trkseg><trkpt lat="52.6" lon="13.5"/></trkseg></trk>
</gpx>"#;

#[test]
fn it_counts_what_the_file_holds() {
    let got = measure(SAMPLE.as_bytes(), &Limits::default()).expect("reads");
    assert_eq!(
        (
            got.tracks,
            got.segments,
            got.routes,
            got.waypoints,
            got.points
        ),
        (1, 2, 1, 1, 1 + 4 + 2)
    );
}

#[test]
fn a_rewrite_reads_back_equal() {
    let out = rewrite(SAMPLE.as_bytes(), &Limits::default()).expect("writes");
    let again = measure(&out, &Limits::default()).expect("reads again");
    assert_eq!(
        again,
        measure(SAMPLE.as_bytes(), &Limits::default()).unwrap()
    );
    assert_eq!(rewrite(&out, &Limits::default()).unwrap(), out);
}

#[test]
fn input_over_the_bound_is_refused_before_it_is_parsed() {
    let limits = Limits::default().with_max_input_bytes(10);
    assert_eq!(
        measure(SAMPLE.as_bytes(), &limits),
        Err(Error::TooLarge("input bytes"))
    );
}

#[test]
fn too_many_points_is_refused() {
    let limits = Limits::default().with_max_points(3);
    assert_eq!(
        measure(SAMPLE.as_bytes(), &limits),
        Err(Error::TooLarge("points"))
    );
    let limits = Limits::default().with_max_parts(1);
    assert_eq!(
        measure(SAMPLE.as_bytes(), &limits),
        Err(Error::TooLarge("segments"))
    );
}

#[test]
fn a_profile_cannot_raise_a_bound_above_the_floor() {
    let limits = Limits::default()
        .with_max_input_bytes(u64::MAX)
        .with_max_points(u64::MAX)
        .with_max_parts(u64::MAX);
    let lowered = limits.within_floor();
    assert_eq!(lowered.max_input_bytes, Floor::INPUT_BYTES);
    assert_eq!(lowered.max_points, Floor::POINTS);
    assert_eq!(lowered.max_parts, Floor::PARTS);
}

#[test]
fn garbage_and_other_xml_are_broken_without_the_parsers_text() {
    for bad in [
        &b""[..],
        b"not xml",
        b"<html/>",
        b"<gpx version=\"9.9\"/>",
        &[0xff, 0xfe, 0x00],
    ] {
        assert_eq!(
            measure(bad, &Limits::default()),
            Err(Error::Broken),
            "{bad:?}"
        );
    }
}

#[test]
fn deep_nesting_is_refused_not_a_crash() {
    let deep = format!(
        "<gpx version=\"1.1\" creator=\"x\">{}{}</gpx>",
        "<a>".repeat(100_000),
        "</a>".repeat(100_000)
    );
    assert_eq!(
        measure(deep.as_bytes(), &Limits::default()),
        Err(Error::Broken)
    );
}

fn points(n: usize, tag: &str) -> String {
    let body = format!("<{tag} lat=\"1\" lon=\"1\"/>").repeat(n);
    format!("<gpx version=\"1.1\" creator=\"x\"><trk><trkseg>{body}</trkseg></trk></gpx>")
}

#[test]
fn m1_the_points_are_counted_in_the_bytes_before_the_parser_builds_anything() {
    let limits = Limits::default().with_max_points(100);
    // Over the limit: refused by the raw scan, also for prefixed names.
    let over = points(101, "trkpt");
    assert_eq!(
        measure(over.as_bytes(), &limits),
        Err(Error::TooLarge("points"))
    );
    let prefixed = over.replace("trkpt", "g:trkpt");
    assert_eq!(
        measure(prefixed.as_bytes(), &limits),
        Err(Error::TooLarge("points"))
    );
    // At the limit: read.
    assert!(measure(points(100, "trkpt").as_bytes(), &limits).is_ok());
    // Waypoints and parts too.
    let wpts = format!(
        "<gpx version=\"1.1\" creator=\"x\">{}</gpx>",
        "<wpt lat=\"1\" lon=\"1\"/>".repeat(11)
    );
    assert_eq!(
        measure(wpts.as_bytes(), &Limits::default().with_max_parts(10)),
        Err(Error::TooLarge("waypoints"))
    );
}

#[test]
fn m1_a_name_that_only_starts_like_a_point_is_not_counted() {
    let limits = Limits::default().with_max_points(1);
    let file = "<gpx version=\"1.1\" creator=\"x\"><trk><trkseg><trkpt lat=\"1\" lon=\"1\"/></trkseg></trk><!-- <trkptx/> <trkpt-more/> --></gpx>";
    assert!(measure(file.as_bytes(), &limits).is_ok());
}

#[test]
fn m2_a_document_type_with_entities_is_refused_not_expanded() {
    let laugh = "<?xml version=\"1.0\"?><!DOCTYPE gpx [<!ENTITY a \"aaaaaaaaaa\"><!ENTITY b \"&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;\">]><gpx version=\"1.1\" creator=\"&b;\"/>";
    assert_eq!(
        measure(laugh.as_bytes(), &Limits::default()),
        Err(Error::Refused("a document type declaration"))
    );
    let lower = laugh.replace("DOCTYPE", "doctype");
    assert_eq!(
        measure(lower.as_bytes(), &Limits::default()),
        Err(Error::Refused("a document type declaration"))
    );
}
