import { onJobDelta } from "$lib/api";

/** Text of replies still being written, keyed by job id (cleared when the job settles). */
class StreamStore {
  partial = $state<Record<string, string>>({});
  private started = false;

  async init(): Promise<void> {
    if (this.started) return;
    this.started = true;
    await onJobDelta((d) => {
      this.partial = { ...this.partial, [d.jobId]: d.text };
    });
  }

  get(jobId: string): string {
    return this.partial[jobId] ?? "";
  }

  clear(jobId: string): void {
    if (!(jobId in this.partial)) return;
    const { [jobId]: _gone, ...rest } = this.partial;
    this.partial = rest;
  }
}

export const stream = new StreamStore();
