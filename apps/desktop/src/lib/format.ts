export const usd = (v: number | null | undefined): string =>
  v === null || v === undefined ? "–" : `$${v.toFixed(4)}`;

export const pct = (v: number): string => `${Math.round(v * 100)}%`;

export function relativeTime(iso: string): string {
  const diff = Date.now() - new Date(iso).getTime();
  const s = Math.round(diff / 1000);
  if (s < 60) return "just now";
  const m = Math.round(s / 60);
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 24) return `${h} h ago`;
  const d = Math.round(h / 24);
  if (d < 30) return `${d} d ago`;
  return new Date(iso).toLocaleDateString();
}

export const times = (n: number): string => `×${n}`;

export const kindLabel: Record<string, string> = {
  analyze: "identify",
  chat: "chat",
  deep_dive: "deep dive",
  ask: "ask",
  sketch: "blueprint",
};
