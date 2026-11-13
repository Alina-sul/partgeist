//! Image handling: stage a photo for identification, store the Claude-drawn blueprint.
//!
//! Photos are never kept. They are downscaled into `photos/` for the one identification call
//! and deleted when the analysis is resolved. The item's picture is an SVG blueprint drawn by
//! Claude from the identification (see `claude::SKETCH_SYSTEM_PROMPT`).

mod photo;
mod svg;

pub use photo::{stage_photo, stage_photo_bytes};
pub use svg::{sanitise_svg, write_sketch};
