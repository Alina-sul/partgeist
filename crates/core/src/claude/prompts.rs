//! Prompt text lives here, nowhere else. Keep it short: every token is paid on every call.

use crate::models::{Category, Item, ItemSummary};

pub const ANALYSIS_SYSTEM_PROMPT: &str = "You identify electronic, audio and technical parts from photos for a beginner's parts catalogue. Be precise, plain-spoken and brief. Never invent part numbers you cannot read. The owner knows nothing about electronics: for every electronic component, module, chip or board always fill description AND used_for. For self-explanatory everyday objects (hand tools, plain cables, screws) keep description to one sentence and set used_for to null.";

pub const DEEP_DIVE_SYSTEM_PROMPT: &str = "You write clear, concrete explanations of electronic and technical parts for a curious beginner. Plain language, short paragraphs, markdown headings and lists only.";

/// JSON Schema enforced by `--json-schema`.
pub fn analysis_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["title", "category_path", "description", "identifiers", "confidence"],
        "properties": {
            "title": {"type": "string", "description": "Short generic name, e.g. 'NE555 timer IC' or '10 kΩ resistor'"},
            "part_number": {"type": ["string", "null"], "description": "Marking or part number if legible"},
            "category_path": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": 3,
                "description": "Category names from root to leaf. Reuse existing names; add at most one new leaf."},
            "description": {"type": "string", "description": "What it is, 2-3 plain sentences for a beginner"},
            "used_for": {"type": ["string", "null"], "description": "What people build with it, 1-2 sentences. null for self-explanatory everyday things (screwdriver, pliers, plain cable)."},
            "identifiers": {"type": "array", "items": {"type": "string"}, "maxItems": 5,
                "description": "Visual cues to recognise it: package, pin count, markings, colour bands"},
            "confidence": {"type": "number", "minimum": 0, "maximum": 1},
            "existing_item_id": {"type": ["string", "null"], "description": "id from the catalogue list if this is the same part"}
        }
    })
}

/// User prompt for identification. `image_path` is read by the CLI's Read tool.
pub fn analysis_prompt(image_path: &str, categories: &[Category], existing: &[ItemSummary]) -> String {
    let mut s = String::with_capacity(2048);
    s.push_str("Read the image at ");
    s.push_str(image_path);
    s.push_str(" and identify the part.\n\nCategories (parent > child):\n");
    s.push_str(&category_lines(categories));
    if !existing.is_empty() {
        s.push_str("\nCatalogue (id | title | part number). Set existing_item_id if the photo shows the same part:\n");
        for it in existing {
            s.push_str(&format!("{} | {} | {}\n", it.id, it.title, it.part_number.as_deref().unwrap_or("-")));
        }
    }
    s.push_str("\nRespond with the JSON object only.");
    s
}

fn category_lines(categories: &[Category]) -> String {
    let roots: Vec<&Category> = categories.iter().filter(|c| c.parent_id.is_none()).collect();
    let mut out = String::new();
    for root in roots {
        let children: Vec<&str> = categories
            .iter()
            .filter(|c| c.parent_id.as_deref() == Some(&root.id))
            .map(|c| c.name.as_str())
            .collect();
        if children.is_empty() {
            out.push_str(&format!("- {}\n", root.name));
        } else {
            out.push_str(&format!("- {} > {}\n", root.name, children.join(" / ")));
        }
    }
    out
}

/// Compact item card appended to the system prompt of a chat session (~150-250 tokens).
pub fn chat_system_prompt(item: &Item, trail: &[String], notes: &[String]) -> String {
    let mut s = format!(
        "You are the assistant inside Partgeist, a beginner's parts catalogue. The user is looking at this item:\n\
         Title: {}\nCategory: {}\n",
        item.title,
        trail.join(" > ")
    );
    if let Some(pn) = &item.part_number {
        s.push_str(&format!("Part number: {pn}\n"));
    }
    s.push_str(&format!("What it is: {}\n", item.description));
    if let Some(u) = &item.used_for {
        s.push_str(&format!("Used for: {u}\n"));
    }
    if !item.identifiers.is_empty() {
        s.push_str(&format!("Identifiers: {}\n", item.identifiers.join("; ")));
    }
    if !notes.is_empty() {
        s.push_str("User notes:\n");
        for n in notes.iter().take(8) {
            s.push_str(&format!("- {n}\n"));
        }
    }
    s.push_str(
        "Explain for a curious beginner: concrete, plain language, short paragraphs, no filler. \
         Use markdown sparingly (lists and `code` only). If unsure, say so.",
    );
    s
}

/// One-shot prompt for the cached "Explain in depth" card.
pub fn deep_dive_prompt(item: &Item, trail: &[String]) -> String {
    format!(
        "Write a beginner's deep dive on this part, in markdown with these sections: \
         How it works · Key specs to look at · Typical circuit or use · Pinout / connections (if applicable) · \
         Common mistakes · Good first experiment. Keep it under 450 words, concrete and plain.\n\n\
         Title: {}\nCategory: {}\nPart number: {}\nDescription: {}\nUsed for: {}",
        item.title,
        trail.join(" > "),
        item.part_number.as_deref().unwrap_or("unknown"),
        item.description,
        item.used_for.as_deref().unwrap_or("-")
    )
}
