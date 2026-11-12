import { onJob, recentJobs } from "$lib/api";
import type { Job } from "$lib/types";
import { stream } from "./stream.svelte";

class JobStore {
  byId = $state<Record<string, Job>>({});
  all = $derived(Object.values(this.byId).sort((a, b) => (a.createdAt < b.createdAt ? 1 : -1)));
  active = $derived(this.all.filter((j) => j.status === "queued" || j.status === "running"));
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
    this.byId = { ...this.byId, [job.id]: job };
    if (job.status === "done" || job.status === "failed") stream.clear(job.id);
  }

  get(id: string): Job | undefined {
    return this.byId[id];
  }
}

export const jobs = new JobStore();
