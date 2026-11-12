<script lang="ts">
  import type { Snippet } from "svelte";
  import { sections } from "$lib/stores/sections.svelte";

  interface Props {
    page: string;
    id: string;
    title: string;
    /** Default when nothing is remembered yet. */
    open?: boolean;
    /** Optional control rendered in the header row (e.g. "regenerate"). */
    action?: Snippet;
    children: Snippet;
  }
  let { page, id, title, open = true, action, children }: Props = $props();

  $effect(() => sections.register(page, id));
  const isOpen = $derived(sections.isOpen(page, id, open));
</script>

<section class="sec">
  <div class="head">
    <button class="toggle" onclick={() => sections.toggle(page, id, open)} aria-expanded={isOpen}>
      <span class="chev" class:open={isOpen}></span>
      <span class="label">{title}</span>
    </button>
    {#if action && isOpen}{@render action()}{/if}
  </div>
  {#if isOpen}
    <div class="body">{@render children()}</div>
  {/if}
</section>

<style>
  .sec {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: var(--space-4);
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    background: none;
    padding: 0;
    cursor: pointer;
  }
  .toggle:hover .label {
    color: var(--ink);
  }
  .chev {
    width: 5px;
    height: 5px;
    border-inline-end: 1.5px solid var(--ink-3);
    border-bottom: 1.5px solid var(--ink-3);
    transform: rotate(-45deg);
    transition: transform var(--dur);
    margin-bottom: 2px;
  }
  :global(:root[dir="rtl"]) .chev {
    transform: rotate(135deg);
  }
  .chev.open,
  :global(:root[dir="rtl"]) .chev.open {
    transform: rotate(45deg);
    margin-bottom: 4px;
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
</style>
