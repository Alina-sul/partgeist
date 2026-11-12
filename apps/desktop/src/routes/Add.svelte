<script lang="ts">
  import { importPhoto, retryJob, startAnalysis } from "$lib/api";
  import DropZone from "$lib/components/DropZone.svelte";
  import JobDot from "$lib/components/JobDot.svelte";
  import ReviewCard from "$lib/components/ReviewCard.svelte";
  import { href } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { paths } from "$lib/stores/paths.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Item } from "$lib/types";

  interface Entry {
    imageId: string;
    jobId: string;
    saved?: Item | null;
  }
  let queue = $state<Entry[]>([]);

  $effect(() => ui.setCrumbs([{ id: "#/add", name: "Add part" }]));

  async function onpaths(files: string[]) {
    for (const path of files) {
      const img = await run(importPhoto(path));
      if (!img) continue;
      const job = await run(startAnalysis(img.id));
      if (!job) continue;
      jobs.put(job);
      queue = [...queue, { imageId: img.id, jobId: job.id }];
    }
  }

  async function retry(jobId: string) {
    const j = await run(retryJob(jobId));
    if (j) jobs.put(j);
  }

  function done(entry: Entry, item: Item | null) {
    queue = queue.map((e) => (e.jobId === entry.jobId ? { ...e, saved: item } : e));
  }

  const statusText: Record<string, string> = {
    queued: "waiting",
    running: "identifying…",
    done: "ready to review",
    failed: "failed",
  };
</script>

<div class="page">
  <div class="page-head">
    <h1>Add a part</h1>
    <span class="label">photo → Claude identifies → you confirm</span>
  </div>

  <DropZone {onpaths} />

  {#if queue.length}
    <div class="queue">
      {#each queue as e (e.jobId)}
        {@const job = jobs.get(e.jobId)}
        {#if e.saved !== undefined}
          <div class="row saved">
            <img class="mini sketch" src={paths.imageUrl(e.imageId, "sketch.png") ?? ""} alt="" />
            {#if e.saved}
              <span class="mono">saved ·</span>
              <a class="serif" href={href(`/i/${e.saved.id}`)}>{e.saved.title}</a>
            {:else}
              <span class="mono muted">discarded</span>
            {/if}
          </div>
        {:else if job?.status === "done" && job.output?.type === "analysis"}
          <ReviewCard
            jobId={e.jobId}
            imageId={e.imageId}
            proposal={job.output}
            ondone={(it) => done(e, it)}
          />
        {:else}
          <div class="row">
            <img class="mini" src={paths.imageUrl(e.imageId, "thumb.jpg") ?? ""} alt="" />
            {#if job}<JobDot status={job.status} />{/if}
            <span class="mono" class:pulse={job?.status === "running"}
              >{statusText[job?.status ?? "queued"]}</span
            >
            {#if job?.status === "failed"}
              <span class="mono muted err">{job.error}</span>
              <button class="btn" onclick={() => retry(e.jobId)}>Retry</button>
            {/if}
          </div>
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .queue {
    margin-top: var(--space-6);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    border: var(--border-soft);
    border-radius: var(--radius);
    padding: var(--space-2) var(--space-3);
    font-size: var(--size-0);
  }
  .mini {
    width: 44px;
    height: 44px;
    object-fit: contain;
    background: #fff;
    border: var(--border-soft);
  }
  .serif {
    font-family: var(--font-title);
    font-size: var(--size-3);
    color: inherit;
  }
  .err {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
