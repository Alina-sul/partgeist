use std::path::Path;

use image::{DynamicImage, Rgb, RgbImage};
use partgeist_core::paths::Paths;
use partgeist_core::Partgeist;
use tempfile::TempDir;

/// A catalogue in a temp dir, without the job worker.
pub fn app() -> (TempDir, Partgeist) {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = Partgeist::open_without_worker(Paths::at(dir.path()).unwrap()).unwrap();
    (dir, app)
}

/// A synthetic "part": grey background with a dark rectangle and three legs.
pub fn fake_photo(path: &Path) {
    let mut img = RgbImage::from_pixel(640, 480, Rgb([200, 200, 196]));
    for y in 150..330 {
        for x in 200..440 {
            img.put_pixel(x, y, Rgb([30, 30, 30]));
        }
    }
    for leg in 0..3 {
        let x0 = 240 + leg * 70;
        for y in 330..400 {
            for x in x0..x0 + 14 {
                img.put_pixel(x, y, Rgb([170, 170, 170]));
            }
        }
    }
    DynamicImage::ImageRgb8(img).save(path).unwrap();
}
