<script lang="ts">
  import {
    discardPhoto,
    fileUrl,
    importPhoto,
    resolveAnalysis,
    retryJob,
    startAnalysis,
  } from "$lib/api";
  import DropZone from "$lib/components/DropZone.svelte";
  import JobDot from "$lib/components/JobDot.svelte";
  import ReviewCard from "$lib/components/ReviewCard.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { href } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Item, Job } from "$lib/types";

  interface Entry {
    photoPaths: string[];
    jobId: string;
    saved?: Item | null;
  }
  let queue = $state<Entry[]>([]);
  // Staged photos not yet sent: several views of one part, or one part per photo.
  let tray = $state<string[]>([]);

  $effect(() => ui.setCrumbs([{ id: "#/add", name: t("add.crumb") }]));

  async function onpaths(files: string[]) {
    for (const path of files) {
      const photo = await run(importPhoto(path));
      if (photo) tray = [...tray, photo];
    }
  }

  async function identify(groups: string[][]) {
    tray = [];
    for (const photoPaths of groups) {
      const job = await run(startAnalysis(photoPaths));
      if (!job) continue;
      jobs.put(job);
      queue = [...queue, { photoPaths, jobId: job.id }];
    }
  }

  async function removeFromTray(photo: string) {
    tray = tray.filter((p) => p !== photo);
    await run(discardPhoto(photo));
  }

  async function retry(jobId: string) {
    const j = await run(retryJob(jobId));
    if (j) jobs.put(j);
  }

  async function discardFailed(entry: Entry) {
    await run(resolveAnalysis(entry.jobId, { type: "discard" }));
    queue = queue.filter((e) => e.jobId !== entry.jobId);
  }

  /** A corrected identification replaces the rejected one in place. */
  function replaced(entry: Entry, job: Job) {
    jobs.put(job);
    queue = queue.map((e) => (e.jobId === entry.jobId ? { ...e, jobId: job.id } : e));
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

  {#if tray.length}
    <div class="tray">
      <span class="label">{t("add.tray", { n: tray.length })}</span>
      <div class="thumbs">
        {#each tray as p (p)}
          <div class="thumb">
            <img src={fileUrl(p)} alt="" />
            <button class="link" onclick={() => removeFromTray(p)}>{t("add.remove")}</button>
          </div>
        {/each}
      </div>
      <div class="actions">
        <button class="btn btn-primary" onclick={() => identify([tray])}
          >{t(tray.length > 1 ? "add.identifyOne" : "add.identify")}</button
        >
        {#if tray.length > 1}
          <button class="btn" onclick={() => identify(tray.map((p) => [p]))}
            >{t("add.identifyEach")}</button
          >
        {/if}
      </div>
    </div>
  {/if}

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
            photoPaths={e.photoPaths}
            proposal={job.output}
            ondone={(it) => done(e, it)}
            onretry={(job) => replaced(e, job)}
          />
        {:else}
          <div class="row">
            <img class="mini" src={fileUrl(e.photoPaths[0] ?? "")} alt="" />
            {#if e.photoPaths.length > 1}<span class="label">+{e.photoPaths.length - 1}</span>{/if}
            {#if job}<JobDot status={job.status} />{/if}
            <span class="mono" class:pulse={job?.status === "running"}
              >{t(statusKey[job?.status ?? "queued"] ?? "add.waiting")}</span
            >
            {#if job?.status === "failed"}
              <span class="mono muted err">{job.error}</span>
              <button class="btn" onclick={() => retry(e.jobId)}>{t("common.tryAgain")}</button>
              <button class="btn btn-quiet" onclick={() => discardFailed(e)}
                >{t("review.discard")}</button
              >
            {/if}
          </div>
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .tray {
    margin-top: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .thumbs {
    display: flex;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .thumb {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .thumb img {
    width: 88px;
    height: 88px;
    object-fit: contain;
    background: #fff;
    border: var(--border-soft);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
  }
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
