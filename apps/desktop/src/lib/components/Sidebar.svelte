<script lang="ts">
  import { href, router } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { theme } from "$lib/stores/theme.svelte";
  import CategoryTree from "./CategoryTree.svelte";

  const name = $derived(router.current.name);
</script>

<aside class="sidebar">
  <div class="drag" data-tauri-drag-region></div>
  <div class="top">
    <a class="wordmark" href={href("/")}>Partgeist</a>
    <a class="btn btn-primary add" href={href("/add")}>+ Add part</a>
  </div>

  <div class="scroll">
    <CategoryTree />
  </div>

  <nav class="bottom">
    <a class="nav" class:active={name === "builds" || name === "build"} href={href("/builds")}
      >Builds</a
    >
    <a class="nav" class:active={name === "activity"} href={href("/activity")}>
      Activity
      {#if jobs.active.length}
        <span class="badge mono pulse">{jobs.active.length}</span>
      {/if}
    </a>
    <a class="nav" class:active={name === "settings"} href={href("/settings")}>Settings</a>
    <button class="nav theme" onclick={() => theme.cycle()} title="Switch theme">
      <span>Theme</span>
      <span class="label">{theme.mode}</span>
    </button>
  </nav>
</aside>

<style>
  .sidebar {
    width: var(--sidebar-w);
    flex-shrink: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--paper-2);
    border-right: var(--border-soft);
  }
  .drag {
    height: 38px;
    flex-shrink: 0;
  }
  .top {
    padding: 0 var(--space-4) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .wordmark {
    font-family: var(--font-title);
    font-size: var(--size-4);
    text-decoration: none;
    letter-spacing: -0.01em;
  }
  .add {
    text-align: center;
    text-decoration: none;
    padding: 8px 12px;
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 0 var(--space-2) var(--space-4);
  }
  .bottom {
    border-top: var(--border-soft);
    padding: var(--space-2);
    display: flex;
    flex-direction: column;
  }
  .nav {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2);
    padding: 6px 8px;
    text-decoration: none;
    color: var(--ink-2);
    font-size: var(--size-1);
    border-radius: var(--radius);
    background: none;
    border: 0;
    cursor: pointer;
    text-align: left;
    width: 100%;
  }
  .nav:hover,
  .nav.active {
    color: var(--ink);
  }
  .nav.active {
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .badge {
    font-size: 11px;
    color: var(--accent);
  }
  .theme .label {
    font-size: 10px;
  }
</style>
