//! `Raster`: the raw picture, checked once at the constructor.
//!
//! Pattern: Value Object with a checked constructor - fields are private, so every raster in the program passed the same check.

use crate::{PixelFormat, RasterProblem};

/// The longest side of a picture, in pixels. The ceilings are compiled in: a caller may check against a LOWER bound of its own, never a higher.
pub const MAX_SIDE: u32 = 32_768;
/// The most pixel bytes of one picture (256 MiB): the compiled ceiling every codec shares.
pub const MAX_BYTES: usize = 256 * 1024 * 1024;

/// A raw picture: pixels row after row, top row first, no padding. The colours are sRGB and the alpha is straight (not
/// premultiplied). `Debug` prints the sizes and the format only, never the pixel bytes (a picture can be a sensitive screenshot of up
/// to 256 MiB).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Raster {
    width: u32,
    height: u32,
    format: PixelFormat,
    bytes: Vec<u8>,
}

impl std::fmt::Debug for Raster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Raster")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("format", &self.format)
            .field("bytes", &format_args!("{} bytes", self.bytes.len()))
            .finish()
    }
}

impl Raster {
    /// The raster of these sizes, format and bytes.
    ///
    /// # Errors
    /// `Empty` for a zero side, `SideTooLarge` above [`MAX_SIDE`], `TooLarge` above [`MAX_BYTES`], `Length` when the bytes are not
    /// exactly width x height x channels.
    pub fn new(
        width: u32,
        height: u32,
        format: PixelFormat,
        bytes: Vec<u8>,
    ) -> Result<Self, RasterProblem> {
        if width == 0 || height == 0 {
            return Err(RasterProblem::Empty);
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(RasterProblem::SideTooLarge);
        }
        let expected = Self::byte_count(width, height, format).ok_or(RasterProblem::TooLarge)?;
        if expected > MAX_BYTES {
            return Err(RasterProblem::TooLarge);
        }
        if bytes.len() != expected {
            return Err(RasterProblem::Length);
        }
        Ok(Self {
            width,
            height,
            format,
            bytes,
        })
    }

    /// The bytes a picture of these sizes needs, before it is made (a codec checks its cap with this before it decodes); none when the
    /// number overflows.
    #[must_use]
    pub fn byte_count(width: u32, height: u32, format: PixelFormat) -> Option<usize> {
        usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?
            .checked_mul(format.channels())
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The pixel format.
    #[must_use]
    pub const fn format(&self) -> PixelFormat {
        self.format
    }

    /// The pixel bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Give the pixel bytes back.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
