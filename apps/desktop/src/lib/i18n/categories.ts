import { categories } from "$lib/stores/categories.svelte";
import { i18n } from "./index.svelte";

// Fallback Hebrew labels for common category names. Categories carry their own `nameHe`
// (proposed by Claude with the path); this list covers older rows that have none.
const HEBREW: Record<string, string> = {
  Electronics: "אלקטרוניקה",
  Resistors: "נגדים",
  Capacitors: "קבלים",
  "Inductors & Transformers": "סלילים ושנאים",
  "Diodes & LEDs": "דיודות ולדים",
  "Transistors & MOSFETs": "טרנזיסטורים ו־MOSFET",
  "Integrated Circuits": "מעגלים משולבים",
  "Voltage Regulators & Power": "מייצבי מתח וספקים",
  "Connectors & Sockets": "מחברים ושקעים",
  "Switches & Buttons": "מתגים וכפתורים",
  "Potentiometers & Encoders": "פוטנציומטרים ומקודדים",
  Sensors: "חיישנים",
  Displays: "תצוגות",
  "Crystals & Oscillators": "גבישים ומתנדים",
  "Relays & Motors": "ממסרים ומנועים",
  "Boards & Modules": "לוחות ומודולים",
  Microcontrollers: "מיקרו־בקרים",
  "Single-board Computers": "מחשבי לוח יחיד",
  "Breakout Modules": "מודולי Breakout",
  "Power Supplies": "ספקי כוח",
  Prototyping: "אב־טיפוס",
  "Music & Audio": "מוזיקה ואודיו",
  "Synth Modules": "מודולי סינת׳",
  "Audio ICs": "שבבי אודיו",
  "Jacks & Audio Connectors": "ג׳קים ומחברי אודיו",
  "Speakers & Transducers": "רמקולים ומתמרים",
  "MIDI & Control": "MIDI ובקרה",
  "Cables & Wire": "כבלים וחוטים",
  "Hook-up Wire": "חוטי חיבור",
  "Jumper Cables": "כבלי ג׳אמפר",
  "USB & Data": "USB ונתונים",
  "Power Cables": "כבלי חשמל",
  Tools: "כלים",
  Soldering: "הלחמה",
  Measurement: "מדידה",
  "Hand Tools": "כלי יד",
  Consumables: "מתכלים",
  Mechanical: "מכני",
  Enclosures: "קופסאות",
  "Fasteners & Standoffs": "ברגים ומרווחים",
  "Knobs & Caps": "כפתורים וכיפות",
  Heatsinks: "גופי קירור",
  "Microcontroller Boards": "לוחות מיקרו־בקר",
  "Power Modules": "מודולי כוח",
  "Sensor Modules": "מודולי חיישנים",
  Other: "אחר",
};

/** Display label for a category in the current language: its own Hebrew name, else the fallback list. */
export function categoryLabel(name: string, nameHe?: string | null): string {
  return i18n.lang === "he" ? nameHe || HEBREW[name] || name : name;
}

/** Label for a category looked up by id in the store (crumbs carry only id + English name). */
export function categoryLabelById(id: string, name: string): string {
  return categoryLabel(name, categories.byId(id)?.nameHe);
}
