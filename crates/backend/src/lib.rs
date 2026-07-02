pub mod bit_depth;
pub mod cache;
pub mod dither;
pub mod error;
pub mod exporter;
pub mod gowall_cli;
pub mod pixel_sort;
pub mod runtime;
pub mod seam_carve;
pub mod shader_pipeline;
pub mod shaders;

pub mod types;

use image::{DynamicImage, ImageError, ImageReader};
use std::path::Path;

pub fn open_image<P: AsRef<Path>>(path: P) -> Result<DynamicImage, ImageError> {
    let mut reader = ImageReader::open(path)?;
    reader.no_limits();
    reader.with_guessed_format()?.decode()
}
