//! Pattern: Value Object – the bounds of one read, handed in by the caller (profile data); [`Floor`] is what no profile may raise.

/// Pattern: Value Object – the bounds of one read. The defaults are changeable data; the caller reads its profile and passes the values,
/// and [`Limits::within_floor`] lowers any value above the floor of the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Largest input file, in bytes.
    pub max_input_bytes: u64,
    /// Most points (track, route and waypoints together).
    pub max_points: u64,
    /// Most tracks, segments, routes and waypoints (each counted on its own).
    pub max_parts: u64,
    /// Deepest nesting of elements (the `extensions` of a file take any XML).
    pub max_depth: u64,
}

/// Pattern: Value Object – the highest value of each bound; code, no profile may raise it (stricter yes, weaker never).
#[derive(Clone, Copy, Debug)]
pub struct Floor;

impl Floor {
    /// Input file.
    pub const INPUT_BYTES: u64 = 64 * 1024 * 1024;
    /// Points.
    pub const POINTS: u64 = 2_000_000;
    /// Tracks, segments, routes, waypoints, each.
    pub const PARTS: u64 = 100_000;
    /// Nesting of elements.
    pub const DEPTH: u64 = 256;
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_points: 500_000,
            max_parts: 10_000,
            max_depth: 64,
        }
    }
}

impl Limits {
    /// With another largest input file.
    #[must_use]
    pub const fn with_max_input_bytes(mut self, bytes: u64) -> Self {
        self.max_input_bytes = bytes;
        self
    }

    /// With another most points.
    #[must_use]
    pub const fn with_max_points(mut self, points: u64) -> Self {
        self.max_points = points;
        self
    }

    /// With another most parts.
    #[must_use]
    pub const fn with_max_parts(mut self, parts: u64) -> Self {
        self.max_parts = parts;
        self
    }

    /// With another deepest nesting.
    #[must_use]
    pub const fn with_max_depth(mut self, depth: u64) -> Self {
        self.max_depth = depth;
        self
    }

    /// The same bounds with every value lowered to its floor where it is above it.
    #[must_use]
    pub const fn within_floor(self) -> Self {
        Self {
            max_input_bytes: min(self.max_input_bytes, Floor::INPUT_BYTES),
            max_points: min(self.max_points, Floor::POINTS),
            max_parts: min(self.max_parts, Floor::PARTS),
            max_depth: min(self.max_depth, Floor::DEPTH),
        }
    }
}

const fn min(a: u64, b: u64) -> u64 {
    if a < b { a } else { b }
}
