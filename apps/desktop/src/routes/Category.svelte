<script lang="ts">
  import { categoryTrail, listItemsInCategory } from "$lib/api";
  import ItemGrid from "$lib/components/ItemGrid.svelte";
  import { href, router } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { ItemSummary } from "$lib/types";

  const id = $derived(router.current.params.id ?? "");
  const category = $derived(categories.byId(id));
  const children = $derived(categories.children(id));
  let items = $state<ItemSummary[]>([]);

  $effect(() => {
    const cid = id;
    void run(categoryTrail(cid)).then((t) => t && ui.setCrumbs(t));
    void run(listItemsInCategory(cid)).then((r) => r && (items = r));
  });
</script>

<div class="page">
  <div class="page-head">
    <h1>{category?.name ?? "…"}</h1>
    <span class="label">{items.length} item{items.length === 1 ? "" : "s"}</span>
  </div>
  {#if children.length}
    <div class="chips">
      {#each children as c (c.id)}
        <a class="chip" href={href(`/c/${c.id}`)}>{c.name} {categories.subtreeCount(c.id) || ""}</a>
      {/each}
    </div>
  {/if}
  <ItemGrid {items} empty="No parts filed here yet." />
  {#if items.length === 0}
    <p class="mt"><a class="link" href={href("/add")}>add a part</a></p>
  {/if}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-5);
  }
  .mt {
    margin-top: var(--space-3);
  }
</style>
