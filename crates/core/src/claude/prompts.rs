//! Prompt text lives here, nowhere else. Keep it short: every token is paid on every call.

use crate::models::{Category, Item, ItemSummary, Language};

pub const ANALYSIS_SYSTEM_PROMPT: &str = "You identify electronic, audio and technical parts from photos for a beginner's parts catalogue. Be precise, plain-spoken and brief. Never invent part numbers you cannot read. The owner knows nothing about electronics: for every electronic component, module, chip or board always fill description AND used_for. For self-explanatory everyday objects (hand tools, plain cables, screws) keep description to one sentence and set used_for to null.";

pub const SKETCH_SYSTEM_PROMPT: &str = "You draw engineering blueprint sketches of electronic and technical parts as SVG. Style: black ink on a white #ffffff background rect, clean technical line drawing, 1.5px strokes, no fill except white, no colour, no gradients, no text except short pin/lead labels and one title line in a monospace font at the bottom. Include: the body from its most recognisable view, leads or pins, polarity or orientation marks, one thin dimension line with the typical size. viewBox 0 0 600 600, drawing centred and filling about 70% of the canvas. Output only the SVG markup. No <script>, no external references.";

/// Appended to every prose-producing system prompt. English adds nothing (zero tokens).
pub fn language_rule(lang: Language) -> &'static str {
    match lang {
        Language::En => "",
        Language::He => " Write all prose (title, description, used_for, answers, explanations) in Hebrew. Keep part numbers, pin names, units and category names exactly as they are, in English.",
    }
}

pub const TRANSLATE_SYSTEM_PROMPT: &str = "You translate short parts-catalogue entries for a beginner. Keep part numbers, pin names, units, values and brand names exactly as written. Natural, plain wording. Respond with the JSON object only.";

/// JSON Schema for a translated item card.
pub fn translate_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["title", "description", "used_for"],
        "properties": {
            "title": {"type": "string", "description": "Translation of Title"},
            "description": {"type": "string", "description": "Translation of Description"},
            "used_for": {"type": ["string", "null"], "description": "Translation of Used for; null only when the source is '-'"}
        }
    })
}

pub fn translate_prompt(item: &Item, to: Language) -> String {
    format!(
        "Translate into {}.\nTitle: {}\nDescription: {}\nUsed for: {}",
        to.name(),
        item.title,
        item.description,
        item.used_for.as_deref().unwrap_or("-")
    )
}

pub const DEEP_DIVE_SYSTEM_PROMPT: &str = "You write clear, concrete explanations of electronic and technical parts for a curious beginner. Plain language, short paragraphs, markdown headings and lists only.";

/// JSON Schema enforced by `--json-schema`.
pub fn analysis_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["title", "category_path", "description", "confidence"],
        "properties": {
            "title": {"type": "string", "description": "Short generic name, e.g. 'NE555 timer IC' or '10 kΩ resistor'"},
            "part_number": {"type": ["string", "null"], "description": "Marking or part number if legible"},
            "category_path": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": 3,
                "description": "English category names from root to leaf, 1-3 levels (e.g. Electronics > Capacitors). Reuse existing names when they fit; otherwise propose new ones that other parts will share."},
            "description": {"type": "string", "description": "What it is, 2-3 plain sentences for a beginner"},
            "used_for": {"type": ["string", "null"], "description": "What people build with it, 1-2 sentences. null for self-explanatory everyday things (screwdriver, pliers, plain cable)."},
            "color": {"type": ["string", "null"], "description": "#rrggbb of the colour that identifies the part at a glance (LED colour, capacitor sleeve, wire insulation); null when colour is not distinctive (black ICs, plain metal)"},
            "confidence": {"type": "number", "minimum": 0, "maximum": 1},
            "existing_item_id": {"type": ["string", "null"], "description": "id from the catalogue list if this is the same part"}
        }
    })
}

/// User prompt for identification; the photo travels alongside as an image content block.
pub fn analysis_prompt(categories: &[Category], existing: &[ItemSummary]) -> String {
    let mut s = String::with_capacity(2048);
    s.push_str("Identify the part in the photo.\n");
    if categories.is_empty() {
        s.push_str("\nThe catalogue has no categories yet; propose a path.\n");
    } else {
        s.push_str("\nCategories (parent > child):\n");
        s.push_str(&category_lines(categories));
    }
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
pub fn chat_system_prompt(item: &Item, trail: &[String], notes: &[String], lang: Language) -> String {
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
    s.push_str(language_rule(lang));
    s
}

pub const ASK_SYSTEM_PROMPT: &str = "You answer questions about a beginner's parts catalogue. Only recommend items from the list given; say plainly when nothing fits. Short, concrete, no filler.";

pub fn ask_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["answer", "item_ids"],
        "properties": {
            "answer": {"type": "string", "description": "Markdown answer for a beginner, under 180 words"},
            "item_ids": {"type": "array", "items": {"type": "string"}, "description": "ids of catalogue items the answer relies on"}
        }
    })
}

/// "What do I have that can…" over a compact listing of the whole catalogue.
pub fn ask_prompt(question: &str, items: &[ItemSummary], description_chars: usize) -> String {
    let mut s = String::with_capacity(4096);
    s.push_str("Catalogue (id | title | part number | count | what it is):\n");
    for it in items {
        let excerpt: String = it.excerpt.chars().take(description_chars).collect();
        s.push_str(&format!(
            "{} | {} | {} | {} | {}\n",
            it.id,
            it.title,
            it.part_number.as_deref().unwrap_or("-"),
            it.count,
            excerpt
        ));
    }
    s.push_str("\nQuestion: ");
    s.push_str(question.trim());
    s.push_str("\nRespond with the JSON object only.");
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

/// One-line brief for the blueprint; the description carries the shape and marking hints.
pub fn sketch_prompt(item: &Item, trail: &[String]) -> String {
    let mut s = format!("Draw: {}", item.title);
    if let Some(pn) = &item.part_number {
        s.push_str(&format!(" ({pn})"));
    }
    if !trail.is_empty() {
        s.push_str(&format!(" — {}", trail.join(" > ")));
    }
    s.push_str(". ");
    s.push_str(&item.description);
    s
}
