# Checklist: fs-format-gpx

Idea: GPX (and later KML/KMZ and GeoJSON tracks) as a format package: read and write tracks, routes and waypoints through the one `Format` trait. Plan: `PLAN-map-feature-cards.md` card 8; Advisor4 answer of 23.12.2026: wrap the existing `gpx` crate (licence checked), the same later for KML and GTFS.

These are the open items for this repo.

- [ ] GPX-1: the format spec (`FormatSpec`: name, media types `application/gpx+xml`, features read) as data, and the thin `Format` wrapper over the existing `gpx` crate (check its licence and maintenance first; no own parser).
- [ ] GPX-2: UNTRUSTED foreign input (Advisor4): size, point count, nesting depth and a decompression-ratio floor as data with floors in code; the file is parsed in a sandboxed native or the split-mode engine, never in the UI process. GPX import comes only once the sandboxed parse path exists (with or after track recording).
- [ ] GPX-3: read `trk` (segments), `rte` and `wpt` into objects (`track`, `route`, `place`) by reference, with time and elevation when present; write them back (round trip test with a real file).
- [ ] GPX-4: an export WITHOUT times, and an export that trims around privacy zones (profile data; Advisor4 on track recording).
- [ ] GPX-5: KML/KMZ and GeoJSON as variants of the same family (each a format object that extends the base), after GPX is green.
- [ ] GPX-6: CI Windows always on (section 4), wasm32 compile watched not forced (user 23.12.: maps stay browser-capable), the conformance kit of the `Format` trait run.
