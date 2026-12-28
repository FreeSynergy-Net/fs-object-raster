//! Pattern: Value Object - the raw picture ([`Raster`]): width, height, a pixel format from a closed set ([`PixelFormat`]) and the
//! pixel bytes, row after row, top row first, no padding between rows.
//!
//! The only way to make a raster is the checked constructor [`Raster::new`]: sizes above zero, below a compiled ceiling, and the bytes
//! exactly `width x height x channels`. Not here: a codec, a file format, a text form (picture bytes are no text, so there is no
//! object kind), colour management.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod format;
mod problem;
mod raster;

pub use format::PixelFormat;
pub use problem::RasterProblem;
pub use raster::{MAX_BYTES, MAX_SIDE, Raster};
