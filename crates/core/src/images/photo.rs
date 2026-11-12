use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GenericImageView, ImageReader};

use crate::config::{ANALYSIS_MAX_EDGE, JPEG_QUALITY};
use crate::paths::Paths;
use crate::Result;

/// Downscales `source` into `photos/<uuid>.jpg` and returns that path. Pure file work.
pub fn stage_photo(paths: &Paths, source: &Path) -> Result<PathBuf> {
    let img = ImageReader::open(source)?.with_guessed_format()?.decode()?;
    let path = paths.photos_dir().join(format!("{}.jpg", uuid::Uuid::new_v4()));
    let file = std::fs::File::create(&path)?;
    let mut encoder = JpegEncoder::new_with_quality(std::io::BufWriter::new(file), JPEG_QUALITY);
    encoder.encode_image(&fit(&img, ANALYSIS_MAX_EDGE).to_rgb8())?;
    Ok(path)
}

/// Downscale so the longest edge is at most `max_edge`; never upscale.
fn fit(img: &DynamicImage, max_edge: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    if w.max(h) <= max_edge {
        return img.clone();
    }
    img.resize(max_edge, max_edge, image::imageops::FilterType::Lanczos3)
}
