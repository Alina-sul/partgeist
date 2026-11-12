<script lang="ts">
  import { askCatalogue, getItem, recentItems, retryJob, searchItems } from "$lib/api";
  import ItemGrid from "$lib/components/ItemGrid.svelte";
  import Markdown from "$lib/components/Markdown.svelte";
  import SearchBar from "$lib/components/SearchBar.svelte";
  import { usd } from "$lib/format";
  import { router } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Item, ItemSummary } from "$lib/types";

  const q = $derived(router.current.query.get("q")?.trim() ?? "");
  let items = $state<ItemSummary[]>([]);
  let loading = $state(false);

  let askJobId = $state<string | null>(null);
  let askItems = $state<ItemSummary[]>([]);
  const askJob = $derived(askJobId ? jobs.get(askJobId) : undefined);
  const askPending = $derived(askJob?.status === "queued" || askJob?.status === "running");
  const askOutput = $derived(
    askJob?.status === "done" && askJob.output?.type === "ask" ? askJob.output : null,
  );

  $effect(() => {
    ui.setCrumbs(q ? [{ id: "#/", name: `search: ${q}` }] : []);
    loading = true;
    askJobId = null;
    const query = q;
    void run(query ? searchItems(query) : recentItems(12)).then((r) => {
      if (r) items = r;
      loading = false;
    });
  });

  const summary = (it: Item): ItemSummary => ({
    id: it.id,
    categoryId: it.categoryId,
    title: it.title,
    partNumber: it.partNumber,
    count: it.count,
    primaryImageId: it.primaryImageId,
    excerpt: it.description.slice(0, 140),
  });

  $effect(() => {
    const ids = askOutput?.itemIds ?? [];
    askItems = [];
    if (ids.length === 0) return;
    void Promise.all(ids.map((id) => run(getItem(id)))).then((found) => {
      askItems = found.filter((it): it is Item => it !== undefined).map(summary);
    });
  });

  $effect(() => {
    if (askJob?.status === "failed") toast.error(askJob.error ?? "Claude could not answer.");
  });

  async function ask() {
    if (!q || askPending) return;
    const j = await run(askCatalogue(q));
    if (j) {
      jobs.put(j);
      askJobId = j.id;
    }
  }

  async function retry() {
    if (!askJobId) return;
    const j = await run(retryJob(askJobId));
    if (j) jobs.put(j);
  }
</script>

<div class="page home">
  <div class="hero" class:compact={!!q}>
    <SearchBar large placeholder="What are you looking for?" onask={ask} />
    <p class="label hint">search by name, part number, what it does, or your notes</p>
  </div>

  <div class="section">
    <div class="label head">
      {#if q}
        {items.length} result{items.length === 1 ? "" : "s"}
      {:else}
        Recently added
      {/if}
    </div>
    {#if loading && items.length === 0}
      <p class="muted mono">Loading…</p>
    {:else}
      <ItemGrid
        {items}
        empty={q
          ? "Nothing matches. Try a different word, or a part number."
          : "Your catalogue is empty. Add a part with a photo and Claude will file it."}
      />
    {/if}
  </div>

  {#if q}
    <div class="ask">
      {#if askOutput}
        <section class="answer">
          <div class="label">Ask · {askOutput.question}</div>
          <Markdown source={askOutput.answer} />
          {#if askItems.length}
            <div class="label">Parts it mentions</div>
            <ItemGrid items={askItems} />
          {/if}
          <div class="row">
            <span class="label cost">{usd(askJob?.costUsd)}</span>
            <button class="link" onclick={ask}>ask again</button>
          </div>
        </section>
      {:else if askPending}
        <p class="muted mono pulse">Claude is reading your catalogue…</p>
      {:else if askJob?.status === "failed"}
        <p class="muted">
          Claude could not answer.
          <button class="link" onclick={retry}>Retry</button>
        </p>
      {:else}
        <p class="muted">
          Not finding it?
          <button class="link strong" onclick={ask}>Ask Claude</button>
          what you have that can do this.
          <span class="label">⌘ enter</span>
        </p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .hero {
    padding: var(--space-7) 0 var(--space-6);
    max-width: 720px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    transition: padding var(--dur);
  }
  .hero.compact {
    padding-top: var(--space-4);
  }
  .hint {
    text-align: center;
  }
  .head {
    margin-bottom: var(--space-4);
  }
  .ask {
    margin-top: var(--space-6);
    font-size: var(--size-1);
  }
  .ask .label {
    margin-left: var(--space-2);
  }
  .strong {
    font-weight: 600;
  }
  .answer {
    border: var(--border);
    border-radius: var(--radius);
    padding: var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .answer .label {
    margin-left: 0;
  }
  .row {
    display: flex;
    gap: var(--space-4);
    align-items: baseline;
  }
  .cost {
    font-size: 10px;
  }
</style>
