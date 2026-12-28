//! Rows of the checked constructor.

use fs_object_raster::{MAX_SIDE, PixelFormat, Raster, RasterProblem};

#[test]
fn a_good_picture_is_made_and_read_back() {
    let raster = Raster::new(2, 1, PixelFormat::Rgba8, vec![0; 8]).expect("good");
    assert_eq!((raster.width(), raster.height()), (2, 1));
    assert_eq!(raster.format(), PixelFormat::Rgba8);
    assert_eq!(raster.bytes().len(), 8);
    assert_eq!(raster.into_bytes().len(), 8);
}

#[test]
fn a_zero_side_is_refused() {
    assert_eq!(
        Raster::new(0, 1, PixelFormat::Rgb8, vec![]),
        Err(RasterProblem::Empty)
    );
    assert_eq!(
        Raster::new(1, 0, PixelFormat::Rgb8, vec![]),
        Err(RasterProblem::Empty)
    );
}

#[test]
fn the_bytes_must_match_exactly() {
    assert_eq!(
        Raster::new(2, 2, PixelFormat::Rgb8, vec![0; 11]),
        Err(RasterProblem::Length)
    );
    assert_eq!(
        Raster::new(2, 2, PixelFormat::Rgb8, vec![0; 13]),
        Err(RasterProblem::Length)
    );
}

#[test]
fn a_huge_picture_is_refused_before_any_bytes_are_looked_at() {
    assert_eq!(
        Raster::new(MAX_SIDE + 1, 1, PixelFormat::Rgb8, vec![]),
        Err(RasterProblem::SideTooLarge)
    );
    assert_eq!(
        Raster::new(MAX_SIDE, MAX_SIDE, PixelFormat::Rgba8, vec![]),
        Err(RasterProblem::TooLarge)
    );
    assert_eq!(
        Raster::byte_count(u32::MAX, u32::MAX, PixelFormat::Rgba8),
        None
    );
}

#[test]
fn the_words_are_stable() {
    assert_eq!(PixelFormat::Rgb8.word(), "rgb8");
    assert_eq!(PixelFormat::Rgba8.channels(), 4);
    assert_eq!(RasterProblem::Length.word(), "raster-length");
    assert_eq!(RasterProblem::Empty.to_string(), "raster-empty");
}

#[test]
fn debug_never_prints_the_pixel_bytes() {
    let raster = Raster::new(1, 1, PixelFormat::Rgb8, vec![123, 45, 67]).unwrap();
    let text = format!("{raster:?}");
    assert!(text.contains("width") && text.contains("3 bytes"));
    assert!(!text.contains("123") && !text.contains("45") && !text.contains("67"));
}
