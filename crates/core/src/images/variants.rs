use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GenericImageView, ImageReader};

use crate::config::{ANALYSIS_MAX_EDGE, JPEG_QUALITY, SKETCH_MAX_EDGE, THUMB_MAX_EDGE};
use crate::paths::Paths;
use crate::Result;

/// Paths of every derived file for one imported photo.
#[derive(Debug, Clone)]
pub struct ImportedImage {
    pub id: String,
    pub original: PathBuf,
    pub analysis: PathBuf,
    pub thumb: PathBuf,
    pub sketch: PathBuf,
}

/// Copies `source` into the image store and writes the analysis, thumbnail and sketch
/// variants. Pure file work; the caller records it in the database.
pub fn import_photo(paths: &Paths, source: &Path) -> Result<ImportedImage> {
    let id = uuid::Uuid::new_v4().to_string();
    let dir = paths.image_dir(&id);
    std::fs::create_dir_all(&dir)?;

    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_else(|| "jpg".into());
    let original = dir.join(format!("original.{ext}"));
    std::fs::copy(source, &original)?;

    let img = ImageReader::open(&original)?.with_guessed_format()?.decode()?;

    let analysis = dir.join("analysis.jpg");
    save_jpeg(&fit(&img, ANALYSIS_MAX_EDGE), &analysis)?;

    let thumb = dir.join("thumb.jpg");
    save_jpeg(&fit(&img, THUMB_MAX_EDGE), &thumb)?;

    let sketch_path = dir.join("sketch.png");
    super::sketch(&fit(&img, SKETCH_MAX_EDGE)).save(&sketch_path)?;

    Ok(ImportedImage { id, original, analysis, thumb, sketch: sketch_path })
}

/// Downscale so the longest edge is at most `max_edge`; never upscale.
pub(crate) fn fit(img: &DynamicImage, max_edge: u32) -> DynamicImage {
    let (w, h) = img.dimensions();
    if w.max(h) <= max_edge {
        return img.clone();
    }
    img.resize(max_edge, max_edge, image::imageops::FilterType::Lanczos3)
}

fn save_jpeg(img: &DynamicImage, path: &Path) -> Result<()> {
    let file = std::fs::File::create(path)?;
    let mut encoder = JpegEncoder::new_with_quality(std::io::BufWriter::new(file), JPEG_QUALITY);
    encoder.encode_image(&img.to_rgb8())?;
    Ok(())
}
