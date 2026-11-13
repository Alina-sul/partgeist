import { onJob, recentJobs } from "$lib/api";
import type { Job } from "$lib/types";
import { stream } from "./stream.svelte";

class JobStore {
  byId = $state<Record<string, Job>>({});
  all = $derived(Object.values(this.byId).sort((a, b) => (a.createdAt < b.createdAt ? 1 : -1)));
  active = $derived(this.all.filter((j) => j.status === "queued" || j.status === "running"));
  /** Bumped when a job that changes item text (translate, rewrite) finishes; grids refetch on it. */
  textVersion = $state(0);
  private started = false;

  async init(): Promise<void> {
    if (this.started) return;
    this.started = true;
    await stream.init();
    await onJob((job) => this.put(job));
    const recent = await recentJobs(40).catch(() => [] as Job[]);
    for (const j of recent) if (!this.byId[j.id]) this.put(j);
  }

  put(job: Job): void {
    const was = this.byId[job.id]?.status;
    this.byId = { ...this.byId, [job.id]: job };
    if (
      job.status === "done" &&
      was !== "done" &&
      (job.kind === "translate" || job.kind === "rewrite")
    ) {
      this.textVersion++;
    }
    if (job.status === "done" || job.status === "failed") stream.clear(job.id);
  }

  get(id: string): Job | undefined {
    return this.byId[id];
  }
}

export const jobs = new JobStore();
