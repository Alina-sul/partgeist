import type { JobKind } from "$lib/types";
import { jobs } from "./jobs.svelte";

/**
 * Tracks jobs of one kind for one item: whether one is in flight, the last error, and a
 * callback when a job finishes after the page was opened (so it can reload what changed).
 */
export function watchJobs(kind: JobKind, itemId: () => string, ondone: () => void) {
  const mine = $derived(jobs.all.filter((j) => j.kind === kind && j.itemId === itemId()));
  const pending = $derived(mine.some((j) => j.status === "queued" || j.status === "running"));
  const error = $derived(pending ? null : (mine.find((j) => j.status === "failed")?.error ?? null));
  let seen: { id: string; key: string | null } | null = null;
  $effect(() => {
    const id = itemId();
    const done = mine.find((j) => j.status === "done");
    const key = done ? `${done.id}:${done.updatedAt}` : null;
    if (!seen || seen.id !== id) {
      seen = { id, key };
    } else if (key !== seen.key) {
      seen = { id, key };
      if (key) ondone();
    }
  });
  return {
    get pending() {
      return pending;
    },
    get error() {
      return error;
    },
  };
}
