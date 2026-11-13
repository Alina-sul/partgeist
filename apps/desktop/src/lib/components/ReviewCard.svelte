<script lang="ts">
  import { categoryForPath, fileUrl, getItem, reidentify, resolveAnalysis } from "$lib/api";
  import { untrack } from "svelte";
  import { pct } from "$lib/format";
  import { categoryLabel } from "$lib/i18n/categories";
  import { t } from "$lib/i18n/index.svelte";

  import { href } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import type { AnalysisProposal, Item, Job } from "$lib/types";
  import CategorySelect from "./CategorySelect.svelte";
  import ColorField from "./ColorField.svelte";
  import Swatch from "./Swatch.svelte";

  interface Props {
    jobId: string;
    photoPaths: string[];
    proposal: AnalysisProposal;
    ondone: (item: Item | null) => void;
    /** A fresh identification was queued for the same photos; the card is replaced by it. */
    onretry: (job: Job) => void;
  }
  let { jobId, photoPaths, proposal, ondone, onretry }: Props = $props();
  let correcting = $state(false);
  let note = $state("");

  // Editable copy of Claude's proposal; the proposal itself never changes after the job ends.
  const p = untrack(() => proposal);
  let title = $state(p.title);
  let partNumber = $state(p.partNumber ?? "");
  let categoryId = $state("");
  let description = $state(p.description);
  let usedFor = $state(p.usedFor ?? "");
  let selfExplanatory = $state(p.usedFor === null);
  let color = $state<string | null>(p.color);
  let count = $state(1);
  let busy = $state(false);
  let existing = $state<Item | null>(null);
  let forceNew = $state(false);

  const suggestedPath = $derived(
    p.categoryPath.map((n, i) => categoryLabel(n, p.categoryPathHe[i])).join(" › "),
  );
  const matchId = p.existingItemId ?? p.localMatchId;

  $effect(() => {
    if (matchId)
      void getItem(matchId)
        .then((i) => (existing = i))
        .catch(() => (existing = null));
  });

  async function resolveCategory(): Promise<string | undefined> {
    if (categoryId) return categoryId;
    const c = await run(categoryForPath(p.categoryPath, p.categoryPathHe));
    if (c) await categories.refresh();
    return c?.id;
  }

  async function create() {
    busy = true;
    const cat = await resolveCategory();
    if (!cat) return void (busy = false);
    const item = await run(
      resolveAnalysis(jobId, {
        type: "create",
        draft: {
          title: title.trim(),
          partNumber: partNumber.trim() || null,
          categoryId: cat,
          description: description.trim(),
          usedFor: selfExplanatory ? null : usedFor.trim() || null,
          count: Math.max(0, Math.round(count)),
          color,
        },
      }),
    );
    busy = false;
    if (item !== undefined) {
      await categories.refresh();
      ondone(item);
    }
  }

  async function merge() {
    if (!existing) return;
    busy = true;
    const item = await run(
      resolveAnalysis(jobId, { type: "merge", itemId: existing.id, quantity: count }),
    );
    busy = false;
    if (item !== undefined) {
      await categories.refresh();
      ondone(item);
    }
  }

  async function again() {
    busy = true;
    const job = await run(reidentify(jobId, note.trim()));
    busy = false;
    if (job) onretry(job);
  }

  async function discard() {
    busy = true;
    const r = await run(resolveAnalysis(jobId, { type: "discard" }));
    busy = false;
    if (r !== undefined) ondone(null);
  }
</script>

<article class="card review">
  <div class="images">
    <div class="photo">
      <img src={fileUrl(photoPaths[0] ?? "")} alt="" />
      <Swatch {color} />
    </div>
    {#if photoPaths.length > 1}
      <div class="more">
        {#each photoPaths.slice(1) as p (p)}<img class="thumb" src={fileUrl(p)} alt="" />{/each}
      </div>
    {/if}
    <span class="label">{t("review.photoNote")}</span>
  </div>

  <div class="form">
    <div class="head">
      <span class="label">{t("review.head", { pct: pct(proposal.confidence) })}</span>
      {#if !correcting}
        <button class="link" onclick={() => (correcting = true)}>{t("review.wrong")}</button>
      {/if}
    </div>

    {#if correcting}
      <div class="correct">
        <textarea
          class="textarea"
          dir="auto"
          rows="2"
          placeholder={t("review.wrongPlaceholder")}
          bind:value={note}
        ></textarea>
        <div class="row">
          <button class="btn btn-primary" onclick={again} disabled={busy || !note.trim()}
            >{t("review.again")}</button
          >
          <button class="btn btn-quiet" onclick={() => (correcting = false)}
            >{t("common.cancel")}</button
          >
        </div>
      </div>
    {/if}

    {#if existing && !forceNew}
      <div class="match">
        <div>
          <div class="label">{t("review.haveIt")}</div>
          <div class="muted small" dir="auto">{t("review.claudeRead", { title: p.title })}</div>
          <a class="serif" href={href(`/i/${existing.id}`)} dir="auto">{existing.title}</a>
          <span class="mono muted">{` ×${existing.count}`}</span>
        </div>
        <div class="row">
          <label class="qty mono">
            {t("review.add")} <input class="input mono" type="number" min="1" bind:value={count} />
          </label>
          <button class="btn btn-primary" onclick={merge} disabled={busy}
            >{t("review.addToIt")}</button
          >
          <button class="btn" onclick={() => (forceNew = true)}>{t("review.createNew")}</button>
          <button class="btn btn-quiet" onclick={discard} disabled={busy}
            >{t("review.discard")}</button
          >
        </div>
      </div>
    {:else}
      <label class="field"
        ><span class="label">{t("field.title")}</span><input
          class="input"
          dir="auto"
          bind:value={title}
        /></label
      >
      <div class="two">
        <label class="field"
          ><span class="label">{t("field.partNumber")}</span><input
            class="input mono"
            bind:value={partNumber}
          /></label
        >
        <label class="field"
          ><span class="label">{t("field.count")}</span><input
            class="input mono"
            type="number"
            min="0"
            bind:value={count}
          /></label
        >
      </div>
      <label class="field">
        <span class="label">{t("field.category")}</span>
        <CategorySelect bind:value={categoryId} suggestion={suggestedPath} />
      </label>
      <label class="field"
        ><span class="label"
          >{t("field.whatItIs")} <span class="muted">{t("field.termHint")}</span></span
        ><textarea class="textarea" dir="auto" bind:value={description}></textarea></label
      >
      <div class="field">
        <label class="check mono">
          <input type="checkbox" bind:checked={selfExplanatory} />
          {t("field.selfExplanatory")}
        </label>
        {#if !selfExplanatory}
          <textarea
            class="textarea"
            dir="auto"
            placeholder={t("field.usedForPlaceholder")}
            bind:value={usedFor}
          ></textarea>
        {/if}
      </div>
      <ColorField bind:value={color} />
      <div class="row">
        <button class="btn btn-primary" onclick={create} disabled={busy || !title.trim()}
          >{t("review.save")}</button
        >
        {#if existing}<button class="btn" onclick={() => (forceNew = false)}
            >{t("review.backToMatch")}</button
          >{/if}
        <button class="btn btn-quiet" onclick={discard} disabled={busy}
          >{t("review.discard")}</button
        >
      </div>
    {/if}
  </div>
</article>

<style>
  .review {
    display: grid;
    grid-template-columns: 260px 1fr;
    gap: var(--space-5);
    padding: var(--space-5);
  }
  .images {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .photo {
    position: relative;
  }
  .images img {
    width: 100%;
    aspect-ratio: 1;
    object-fit: contain;
    border: var(--border-soft);
    border-radius: var(--radius);
    background: #fff;
  }
  .more {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .thumb {
    width: 56px;
    height: 56px;
    object-fit: contain;
    border: var(--border-soft);
    background: #fff;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .correct {
    border-inline-start: 2px solid var(--accent);
    padding-inline-start: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .small {
    font-size: var(--size-0);
    margin-bottom: var(--space-2);
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 120px;
    gap: var(--space-4);
  }
  .row {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    flex-wrap: wrap;
  }
  .check {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    font-size: var(--size-0);
    color: var(--ink-2);
    margin-bottom: var(--space-2);
  }
  .match {
    border-inline-start: 2px solid var(--accent);
    padding-inline-start: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .serif {
    font-family: var(--font-title);
    font-size: var(--size-3);
    color: inherit;
  }
  .qty {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--size-0);
  }
  .qty input {
    width: 64px;
  }
</style>
