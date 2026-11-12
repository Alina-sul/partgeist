<script lang="ts">
  import { categoryForPath, getItem, resolveAnalysis } from "$lib/api";
  import { untrack } from "svelte";
  import { pct } from "$lib/format";
  import { href } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { paths } from "$lib/stores/paths.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import type { AnalysisProposal, Item } from "$lib/types";
  import CategorySelect from "./CategorySelect.svelte";

  interface Props {
    jobId: string;
    imageId: string;
    proposal: AnalysisProposal;
    ondone: (item: Item | null) => void;
  }
  let { jobId, imageId, proposal, ondone }: Props = $props();

  // Editable copy of Claude's proposal; the proposal itself never changes after the job ends.
  const p = untrack(() => proposal);
  let title = $state(p.title);
  let partNumber = $state(p.partNumber ?? "");
  let categoryId = $state("");
  let description = $state(p.description);
  let usedFor = $state(p.usedFor ?? "");
  let selfExplanatory = $state(p.usedFor === null);
  let identifiers = $state(p.identifiers.join("\n"));
  let count = $state(1);
  let busy = $state(false);
  let existing = $state<Item | null>(null);
  let forceNew = $state(false);

  const suggestedPath = p.categoryPath.join(" › ");
  const matchId = p.existingItemId ?? p.localMatchId;

  $effect(() => {
    if (matchId)
      void getItem(matchId)
        .then((i) => (existing = i))
        .catch(() => (existing = null));
  });

  async function resolveCategory(): Promise<string | undefined> {
    if (categoryId) return categoryId;
    const c = await run(categoryForPath(p.categoryPath));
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
          identifiers: identifiers
            .split("\n")
            .map((s) => s.trim())
            .filter(Boolean),
          count: Math.max(0, Math.round(count)),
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

  async function discard() {
    busy = true;
    const r = await run(resolveAnalysis(jobId, { type: "discard" }));
    busy = false;
    if (r !== undefined) ondone(null);
  }
</script>

<article class="card review">
  <div class="images">
    <img class="sketch" src={paths.imageUrl(imageId, "sketch.png") ?? ""} alt="" />
    <img src={paths.imageUrl(imageId, "thumb.jpg") ?? ""} alt="" />
  </div>

  <div class="form">
    <div class="head">
      <span class="label">Claude's identification · {pct(proposal.confidence)} confident</span>
    </div>

    {#if existing && !forceNew}
      <div class="match">
        <div>
          <div class="label">You already have this</div>
          <a class="serif" href={href(`/i/${existing.id}`)}>{existing.title}</a>
          <span class="mono muted">{` ×${existing.count}`}</span>
        </div>
        <div class="row">
          <label class="qty mono">
            add <input class="input mono" type="number" min="1" bind:value={count} />
          </label>
          <button class="btn btn-primary" onclick={merge} disabled={busy}>Add to it</button>
          <button class="btn" onclick={() => (forceNew = true)}>Create as new item</button>
          <button class="btn btn-quiet" onclick={discard} disabled={busy}>Discard</button>
        </div>
      </div>
    {:else}
      <label class="field"
        ><span class="label">Title</span><input class="input" bind:value={title} /></label
      >
      <div class="two">
        <label class="field"
          ><span class="label">Part number</span><input
            class="input mono"
            bind:value={partNumber}
          /></label
        >
        <label class="field"
          ><span class="label">Count</span><input
            class="input mono"
            type="number"
            min="0"
            bind:value={count}
          /></label
        >
      </div>
      <label class="field">
        <span class="label">Category</span>
        <CategorySelect bind:value={categoryId} suggestion={suggestedPath} />
      </label>
      <label class="field"
        ><span class="label">What it is</span><textarea class="textarea" bind:value={description}
        ></textarea></label
      >
      <div class="field">
        <label class="check mono">
          <input type="checkbox" bind:checked={selfExplanatory} />
          Self-explanatory, no "used for" needed
        </label>
        {#if !selfExplanatory}
          <textarea class="textarea" placeholder="What people build with it" bind:value={usedFor}
          ></textarea>
        {/if}
      </div>
      <label class="field"
        ><span class="label">How to recognise it, one per line</span><textarea
          class="textarea mono"
          bind:value={identifiers}
        ></textarea></label
      >
      <div class="row">
        <button class="btn btn-primary" onclick={create} disabled={busy || !title.trim()}
          >Save to catalogue</button
        >
        {#if existing}<button class="btn" onclick={() => (forceNew = false)}>Back to match</button
          >{/if}
        <button class="btn btn-quiet" onclick={discard} disabled={busy}>Discard</button>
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
  .images img {
    width: 100%;
    aspect-ratio: 1;
    object-fit: contain;
    border: var(--border-soft);
    border-radius: var(--radius);
    background: #fff;
  }
  :global(:root[data-theme="dark"]) .images img.sketch {
    background: #0e0e0e;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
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
    border-left: 2px solid var(--accent);
    padding-left: var(--space-4);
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
