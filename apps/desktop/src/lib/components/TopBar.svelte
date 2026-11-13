<script lang="ts">
  import { categoryLabelById } from "$lib/i18n/categories";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { href, router } from "$lib/router.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import SearchBar from "./SearchBar.svelte";

  const isHome = $derived(router.current.name === "home");
</script>

<header class="topbar" data-tauri-drag-region>
  <nav class="crumbs mono" aria-label={t("topbar.breadcrumb")}>
    <a href={href("/")}>Partgeist</a>
    {#each ui.crumbs as c (c.id)}
      <span class="sep">{i18n.dir === "rtl" ? "‹" : "›"}</span>
      {#if c.id.startsWith("#")}
        <a href={c.id} dir="auto">{c.name}</a>
      {:else}
        <a href={href(`/c/${c.id}`)}>{categoryLabelById(c.id, c.name)}</a>
      {/if}
    {/each}
  </nav>
  {#if !isHome}
    <div class="search">
      <SearchBar />
    </div>
  {/if}
</header>

<style>
  .topbar {
    height: 52px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-5);
    padding: 0 var(--space-7);
    border-bottom: var(--border-soft);
  }
  .crumbs {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--size-0);
    overflow: hidden;
    white-space: nowrap;
  }
  .crumbs a {
    color: var(--ink-2);
    text-decoration: none;
  }
  .crumbs a:hover {
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .sep {
    color: var(--ink-3);
  }
  .search {
    width: 260px;
  }
</style>
