/** Claude writes item text as short paragraphs with technical terms marked `[[term|hint]]`. */
export interface Run {
  text: string;
  term: boolean;
  /** The few-word explanation Claude attached to the term, when it gave one. */
  hint: string | null;
}

const TERM = /\[\[([^\]|\n]+)(?:\|([^\]\n]*))?\]\]/g;

/** Splits item text into paragraphs, each a list of plain and term runs. */
export function parseRich(text: string): Run[][] {
  return text
    .split(/\n+/)
    .map((p) => p.trim())
    .filter(Boolean)
    .map(paragraphRuns);
}

function paragraphRuns(p: string): Run[] {
  const runs: Run[] = [];
  let last = 0;
  for (const m of p.matchAll(TERM)) {
    if (m.index > last) runs.push({ text: p.slice(last, m.index), term: false, hint: null });
    const hint = m[2]?.trim();
    runs.push({ text: (m[1] ?? "").trim(), term: true, hint: hint || null });
    last = m.index + m[0].length;
  }
  if (last < p.length) runs.push({ text: p.slice(last), term: false, hint: null });
  return runs;
}

/** The same text without the markers (hints dropped), for excerpts. */
export const plain = (text: string): string => text.replace(TERM, "$1");
