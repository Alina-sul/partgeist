<script lang="ts">
  import { recentItems, searchItems } from "$lib/api";
  import ItemGrid from "$lib/components/ItemGrid.svelte";
  import SearchBar from "$lib/components/SearchBar.svelte";
  import { router } from "$lib/router.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { ItemSummary } from "$lib/types";

  const q = $derived(router.current.query.get("q")?.trim() ?? "");
  let items = $state<ItemSummary[]>([]);
  let loading = $state(false);

  $effect(() => {
    ui.setCrumbs(q ? [{ id: "#/", name: `search: ${q}` }] : []);
    loading = true;
    const query = q;
    void run(query ? searchItems(query) : recentItems(12)).then((r) => {
      if (r) items = r;
      loading = false;
    });
  });
</script>

<div class="page home">
  <div class="hero" class:compact={!!q}>
    <SearchBar large placeholder="What are you looking for?" />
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
</style>
