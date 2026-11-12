use std::path::PathBuf;

use crate::config::SKETCH_MAX_BYTES;
use crate::paths::Paths;
use crate::{Error, Result};

/// Elements and attributes that would let an SVG run code or reach the network. The webview
/// shows the blueprint through `<img>`, which already blocks them, but we never store them.
const FORBIDDEN: &[&str] =
    &["<script", "<foreignobject", "<image", "<use", "xlink:href", "href=\"http", "javascript:"];

/// Extracts the `<svg>…</svg>` element from a model reply and refuses anything unsafe or
/// implausibly large.
pub fn sanitise_svg(raw: &str) -> Result<String> {
    let start = raw.find("<svg").ok_or_else(|| Error::Claude("reply has no <svg>".into()))?;
    let end = raw.rfind("</svg>").ok_or_else(|| Error::Claude("reply has no </svg>".into()))?;
    if end < start {
        return Err(Error::Claude("malformed svg".into()));
    }
    let svg = &raw[start..end + "</svg>".len()];
    if svg.len() > SKETCH_MAX_BYTES {
        return Err(Error::Claude(format!("svg too large ({} bytes)", svg.len())));
    }
    let lower = svg.to_ascii_lowercase();
    if FORBIDDEN.iter().any(|f| lower.contains(f)) || has_event_handler(&lower) {
        return Err(Error::Claude("svg contains active content".into()));
    }
    Ok(svg.to_string())
}

/// `onclick=`, `onload=` and friends.
fn has_event_handler(lower: &str) -> bool {
    lower.match_indices(" on").any(|(i, _)| {
        lower[i + 3..].chars().take_while(|c| c.is_ascii_alphabetic()).count() > 0
            && lower[i + 3..].trim_start_matches(|c: char| c.is_ascii_alphabetic()).starts_with('=')
    })
}

/// Writes the item's blueprint to `images/<item_id>/sketch.svg` and returns the path.
pub fn write_sketch(paths: &Paths, item_id: &str, svg: &str) -> Result<PathBuf> {
    let dir = paths.item_image_dir(item_id);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("sketch.svg");
    std::fs::write(&path, svg)?;
    Ok(path)
}
