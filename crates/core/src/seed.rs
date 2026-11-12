//! Default category tree for a fresh database. Claude files parts into this tree and may add
//! sub-categories; the user can rename or remove anything later.

use crate::db::Db;
use crate::Result;

/// (parent, children). Order is the sidebar order.
const TREE: &[(&str, &[&str])] = &[
    (
        "Electronics",
        &[
            "Resistors",
            "Capacitors",
            "Inductors & Transformers",
            "Diodes & LEDs",
            "Transistors & MOSFETs",
            "Integrated Circuits",
            "Voltage Regulators & Power",
            "Connectors & Sockets",
            "Switches & Buttons",
            "Potentiometers & Encoders",
            "Sensors",
            "Displays",
            "Crystals & Oscillators",
            "Relays & Motors",
        ],
    ),
    (
        "Boards & Modules",
        &["Microcontrollers", "Single-board Computers", "Breakout Modules", "Power Supplies", "Prototyping"],
    ),
    (
        "Music & Audio",
        &[
            "Synth Modules",
            "Audio ICs",
            "Jacks & Audio Connectors",
            "Speakers & Transducers",
            "MIDI & Control",
        ],
    ),
    ("Cables & Wire", &["Hook-up Wire", "Jumper Cables", "USB & Data", "Power Cables"]),
    ("Tools", &["Soldering", "Measurement", "Hand Tools", "Consumables"]),
    ("Mechanical", &["Enclosures", "Fasteners & Standoffs", "Knobs & Caps", "Heatsinks"]),
    ("Other", &[]),
];

/// Inserts the default tree if the database has no categories yet.
pub fn seed_if_empty(db: &Db) -> Result<bool> {
    if !db.list_categories()?.is_empty() {
        return Ok(false);
    }
    for (parent, children) in TREE {
        let p = db.insert_category(None, parent)?;
        for child in children.iter() {
            db.insert_category(Some(&p.id), child)?;
        }
    }
    Ok(true)
}
