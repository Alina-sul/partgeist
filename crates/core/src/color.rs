//! The one colour a part may carry: a swatch shown on its blueprint.

/// Accepts `#rgb`, `#rrggbb`, with or without `#`, any case; returns lowercase `#rrggbb`.
pub fn normalise_hex(raw: &str) -> Option<String> {
    let hex = raw.trim().trim_start_matches('#');
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let full: String = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 => hex.to_string(),
        _ => return None,
    };
    Some(format!("#{}", full.to_ascii_lowercase()))
}
