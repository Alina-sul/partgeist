//! Image pipeline: import a photo, derive the variants the app needs, draw the blueprint.

mod sketch;
mod variants;

pub use sketch::sketch;
pub use variants::{import_photo, ImportedImage};
