import { t, type Key } from "$lib/i18n/index.svelte";
import type { JobStatus } from "$lib/types";

export const usd = (v: number | null | undefined): string =>
  v === null || v === undefined ? "–" : `$${v.toFixed(4)}`;

export const pct = (v: number): string => `${Math.round(v * 100)}%`;

export function relativeTime(iso: string): string {
  const diff = Date.now() - new Date(iso).getTime();
  const s = Math.round(diff / 1000);
  if (s < 60) return t("time.justNow");
  const m = Math.round(s / 60);
  if (m < 60) return t("time.minAgo", { n: m });
  const h = Math.round(m / 60);
  if (h < 24) return t("time.hAgo", { n: h });
  const d = Math.round(h / 24);
  if (d < 30) return t("time.dAgo", { n: d });
  return new Date(iso).toLocaleDateString();
}

export const times = (n: number): string => `×${n}`;

const statuses: Record<JobStatus, Key> = {
  queued: "status.queued",
  running: "status.running",
  done: "status.done",
  failed: "status.failed",
};
export const statusLabel = (status: JobStatus): string => t(statuses[status]);

export const buildStatusLabel = (status: "planned" | "built"): string =>
  t(status === "built" ? "buildStatus.built" : "buildStatus.planned");
