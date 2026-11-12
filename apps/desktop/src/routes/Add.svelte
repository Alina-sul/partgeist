<script lang="ts">
  import { fileUrl, importPhoto, retryJob, startAnalysis } from "$lib/api";
  import DropZone from "$lib/components/DropZone.svelte";
  import JobDot from "$lib/components/JobDot.svelte";
  import ReviewCard from "$lib/components/ReviewCard.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { href } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Item } from "$lib/types";

  interface Entry {
    photoPath: string;
    jobId: string;
    saved?: Item | null;
  }
  let queue = $state<Entry[]>([]);

  $effect(() => ui.setCrumbs([{ id: "#/add", name: t("add.crumb") }]));

  async function onpaths(files: string[]) {
    for (const path of files) {
      const photo = await run(importPhoto(path));
      if (!photo) continue;
      const job = await run(startAnalysis(photo));
      if (!job) continue;
      jobs.put(job);
      queue = [...queue, { photoPath: photo, jobId: job.id }];
    }
  }

  async function retry(jobId: string) {
    const j = await run(retryJob(jobId));
    if (j) jobs.put(j);
  }

  function done(entry: Entry, item: Item | null) {
    queue = queue.map((e) => (e.jobId === entry.jobId ? { ...e, saved: item } : e));
  }

  const statusKey: Record<string, Key> = {
    queued: "add.waiting",
    running: "add.identifying",
    done: "add.ready",
    failed: "add.failed",
  };
</script>

<div class="page">
  <div class="page-head">
    <h1>{t("add.title")}</h1>
    <span class="label">{t("add.subtitle")}</span>
  </div>

  <DropZone {onpaths} />

  {#if queue.length}
    <div class="queue">
      {#each queue as e (e.jobId)}
        {@const job = jobs.get(e.jobId)}
        {#if e.saved !== undefined}
          <div class="row saved">
            {#if e.saved}
              <span class="mono">{t("add.saved")}</span>
              <a class="serif" href={href(`/i/${e.saved.id}`)} dir="auto">{e.saved.title}</a>
            {:else}
              <span class="mono muted">{t("add.discarded")}</span>
            {/if}
          </div>
        {:else if job?.status === "done" && job.output?.type === "analysis"}
          <ReviewCard
            jobId={e.jobId}
            photoPath={e.photoPath}
            proposal={job.output}
            ondone={(it) => done(e, it)}
          />
        {:else}
          <div class="row">
            <img class="mini" src={fileUrl(e.photoPath)} alt="" />
            {#if job}<JobDot status={job.status} />{/if}
            <span class="mono" class:pulse={job?.status === "running"}
              >{t(statusKey[job?.status ?? "queued"] ?? "add.waiting")}</span
            >
            {#if job?.status === "failed"}
              <span class="mono muted err">{job.error}</span>
              <button class="btn" onclick={() => retry(e.jobId)}>{t("common.retry")}</button>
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
