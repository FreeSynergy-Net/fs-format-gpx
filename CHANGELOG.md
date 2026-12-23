# Changelog

## 0.0.1

- Nesting depth is bounded in the raw bytes before the parser runs (`Limits::max_depth`, default 64, floor 256): a 200,000 deep `extensions` kept the parser busy for more than ten minutes. A small lexer counts it (comments, CDATA, processing instructions and quoted values skipped whole). Written with AI help (Claude Sonnet 5.5, worker).

- Added (AI-written, Claude Sonnet 5.5, c8): `measure` (what a GPX file holds, under `Limits`) and `rewrite` (the same tracks, routes and waypoints as plain GPX 1.1), `Limits` with `Floor` (input bytes before parse, points and parts after), `Error`; over the foreign `gpx` crate 0.10.0 (MIT), unchanged. Working version, only lightly tested.
