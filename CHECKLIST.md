# Checklist: fs-format-gpx

Idea: GPX (and later KML/KMZ and GeoJSON tracks) as a format package: read and write tracks, routes and waypoints through the one `Format` trait. Plan: `PLAN-map-feature-cards.md` card 8; Advisor4 answer of 23.12.2026: wrap the existing `gpx` crate (licence checked), the same later for KML and GTFS.

These are the open items for this repo.

- [ ] GPX-1 (core done 22.12.: `measure` and `rewrite` over the `gpx` crate, MIT, 0.10.0; what is left: the `Format` trait wrapper once the format trait with `convert_content` is released): the format spec (`FormatSpec`: name, media types `application/gpx+xml`, features read) as data, and the thin `Format` wrapper over the existing `gpx` crate (check its licence and maintenance first; no own parser).
- [ ] GPX-2 (done 22.12.: `Limits` with floors, input size, a raw scan of the opening tags (points, parts) and a refusal of any DOCTYPE before the parser builds anything, hostile tests (amplification, billion laughs); UTF-8 only incl. a whole-input `from_utf8` check (A1, 22.12.); DONE 23.12.: nesting depth (`Limits::max_depth`, default 64, floor 256, counted by a small lexer in `depth.rs` that skips comments, CDATA, processing instructions and quoted values; a 200,000 deep file kept the parser busy for more than ten minutes before); left: and entity expansion are the foreign parser's own, to be probed with a hostile file; the sandboxed parse path): UNTRUSTED foreign input (Advisor4): size, point count, nesting depth and a decompression-ratio floor as data with floors in code; the file is parsed in a sandboxed native or the split-mode engine, never in the UI process. GPX import comes only once the sandboxed parse path exists (with or after track recording).
- [ ] GPX-3 (done 22.12.: counting and a re-write that reads back equal; left: the objects `track`/`route`/`place` by reference with time and elevation): read `trk` (segments), `rte` and `wpt` into objects (`track`, `route`, `place`) by reference, with time and elevation when present; write them back (round trip test with a real file).
- [ ] GPX-4: an export WITHOUT times, and an export that trims around privacy zones (profile data; Advisor4 on track recording).
- [ ] GPX-5: KML/KMZ and GeoJSON as variants of the same family (each a format object that extends the base), after GPX is green.
- [ ] GPX-6: CI Windows always on (section 4), wasm32 compile watched not forced (user 23.12.: maps stay browser-capable), the conformance kit of the `Format` trait run.
- [ ] GPX-7 (A4 cards before any release): the format trait (section 7a.5); `ByteCount` and the defaults as data (a profile, not constants in code); error texts as text objects; the scan overcounts tags inside comments and CDATA on purpose (a card to measure whether a streaming parse is worth it).

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Leftovers of 16.12. (wind-down)
- [ ] MAP-8: MAP-8: Finish fs-format-gpx: nesting depth (GPX-2), objects by reference (GPX-3), export without times or privacy zones (GPX-4), conformance kit (GPX-6).
- [ ] MAP-9: MAP-9: Run the parsing of foreign geo files (GPX, KML, GTFS, shapefile) in a sandboxed runner, never in the UI process; Windows confinement is open.
