import { i18n } from "./index.svelte";

// Hebrew labels for the seeded tree (crates/core/src/seed.rs). Names stay English in the
// database and in every call to the backend; only the display changes.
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
  Other: "אחר",
};

/** Display label for a category name in the current language. */
export function categoryLabel(name: string): string {
  return i18n.lang === "he" ? (HEBREW[name] ?? name) : name;
}
