//! `PixelFormat`: how the bytes of one pixel are laid out.
//!
//! Pattern: Value Object - a closed set, one stable kebab word each.

/// The layout of one pixel, 8 bits per channel. More formats (16-bit) come as a later step of this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PixelFormat {
    /// Red, green, blue.
    Rgb8,
    /// Red, green, blue, alpha (not premultiplied).
    Rgba8,
}

impl PixelFormat {
    /// The bytes of one pixel.
    #[must_use]
    pub const fn channels(self) -> usize {
        match self {
            Self::Rgb8 => 3,
            Self::Rgba8 => 4,
        }
    }

    /// The stable word of the format.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Rgb8 => "rgb8",
            Self::Rgba8 => "rgba8",
        }
    }
}
