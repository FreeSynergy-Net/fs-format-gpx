# fs-format-gpx

The GPX format (and, later, KML/KMZ and GeoJSON tracks) as a FreeSynergy format package: read and write tracks, routes and waypoints through the one `Format` trait, so every program gets the same import and export. It wraps the existing `gpx` crate (no own parser); a file is untrusted foreign input and is bounded and parsed away from the UI process.

## Status

Nothing is built yet. This repo holds the idea and its open items (see CHECKLIST.md).

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
