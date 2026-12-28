//! Why a raster is refused.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why a raster is refused by [`crate::Raster::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RasterProblem {
    /// Width or height is zero.
    Empty,
    /// A side is above [`crate::MAX_SIDE`].
    SideTooLarge,
    /// The picture would be above [`crate::MAX_BYTES`].
    TooLarge,
    /// The bytes are not exactly width x height x channels.
    Length,
}

impl RasterProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Empty => "raster-empty",
            Self::SideTooLarge => "raster-side-too-large",
            Self::TooLarge => "raster-too-large",
            Self::Length => "raster-length",
        }
    }
}

impl fmt::Display for RasterProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for RasterProblem {}
