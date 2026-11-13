<script lang="ts">
  import { categoryTrail, listItemsInCategory } from "$lib/api";
  import ItemGrid from "$lib/components/ItemGrid.svelte";
  import { categoryLabel } from "$lib/i18n/categories";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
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
    void i18n.lang;
    void jobs.textVersion;
    void run(categoryTrail(cid)).then((t) => t && ui.setCrumbs(t));
    void run(listItemsInCategory(cid)).then((r) => r && (items = r));
  });
</script>

<div class="page">
  <div class="page-head">
    <h1>{category ? categoryLabel(category.name, category.nameHe) : "…"}</h1>
    <span class="label">{i18n.n("category.item", "category.items", items.length)}</span>
  </div>
  {#if children.length}
    <div class="chips">
      {#each children as c (c.id)}
        <a class="chip" href={href(`/c/${c.id}`)}
          >{categoryLabel(c.name, c.nameHe)} {categories.subtreeCount(c.id) || ""}</a
        >
      {/each}
    </div>
  {/if}
  <ItemGrid {items} empty={t("category.empty")} />
  {#if items.length === 0}
    <p class="mt"><a class="link" href={href("/add")}>{t("category.addPart")}</a></p>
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
