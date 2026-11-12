//! The "blueprint": a black-on-white line drawing of the photographed part.
//!
//! Gaussian blur → Canny edges → invert. Deterministic, instant and token-free, and it shows
//! the real part's outline, legs and markings so it can be compared with the one in hand.

use image::{DynamicImage, GrayImage, Luma};
use imageproc::distance_transform::Norm;
use imageproc::edges::canny;
use imageproc::filter::gaussian_blur_f32;
use imageproc::morphology::dilate;

use crate::config::{SKETCH_BLUR_SIGMA, SKETCH_CANNY_HIGH, SKETCH_CANNY_LOW};

pub fn sketch(img: &DynamicImage) -> GrayImage {
    let gray = img.to_luma8();
    let blurred = gaussian_blur_f32(&gray, SKETCH_BLUR_SIGMA);
    let edges = canny(&blurred, SKETCH_CANNY_LOW, SKETCH_CANNY_HIGH);
    // One pixel of dilation makes the lines read as ink rather than hairlines once scaled.
    let thick = dilate(&edges, Norm::LInf, 1);
    let mut out = thick;
    for px in out.pixels_mut() {
        *px = Luma([255 - px[0]]);
    }
    out
}
