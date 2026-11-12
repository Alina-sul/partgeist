import type { JobKind } from "$lib/types";
import { jobs } from "./jobs.svelte";

/**
 * Tracks jobs of one kind for one item: whether one is in flight, the last error, and a
 * callback for every job that finishes while the page is open (so it can reload what changed).
 */
export function watchJobs(kind: JobKind, itemId: () => string, ondone: () => void) {
  const mine = $derived(jobs.all.filter((j) => j.kind === kind && j.itemId === itemId()));
  const pending = $derived(mine.some((j) => j.status === "queued" || j.status === "running"));
  const failed = $derived(pending ? undefined : mine.find((j) => j.status === "failed"));
  let dismissed = $state<string | null>(null);
  const error = $derived(failed && failed.id !== dismissed ? (failed.error ?? "") : null);
  // Done jobs already accounted for; a fresh set per item so old jobs never count as new.
  let seen: { id: string; done: Set<string> } | null = null;
  $effect(() => {
    const id = itemId();
    const done = mine.filter((j) => j.status === "done").map((j) => `${j.id}:${j.updatedAt}`);
    if (!seen || seen.id !== id) {
      seen = { id, done: new Set(done) };
      return;
    }
    const fresh = done.filter((k) => !seen?.done.has(k));
    if (fresh.length === 0) return;
    for (const k of fresh) seen.done.add(k);
    ondone();
  });
  return {
    get pending() {
      return pending;
    },
    get error() {
      return error;
    },
    /** Id of the failed job behind `error`, for retrying it. */
    get failedId() {
      return failed?.id ?? null;
    },
    dismiss() {
      dismissed = failed?.id ?? null;
    },
  };
}
