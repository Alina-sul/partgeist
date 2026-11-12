<script lang="ts">
  import { fileUrl } from "$lib/api";

  interface Props {
    sketchPath: string | null;
    /** A sketch job is queued or running for this item. */
    pending: boolean;
    error?: string | null;
    onredraw: () => void;
  }
  let { sketchPath, pending, error = null, onredraw }: Props = $props();

  // Cache-bust so a redrawn blueprint at the same path replaces the old one.
  const src = $derived(sketchPath ? `${fileUrl(sketchPath)}?v=${Date.now()}` : null);
</script>

<div class="panel">
  <div class="frame">
    {#if src}
      <img class="sketch" {src} alt="" />
    {:else if pending}
      <span class="label pulse">drawing blueprint…</span>
    {:else}
      <span class="label">no blueprint yet</span>
    {/if}
  </div>
  <div class="controls">
    {#if pending}
      <span class="label pulse">{sketchPath ? "redrawing…" : "Claude is drawing…"}</span>
    {:else}
      <button class="link" onclick={onredraw}
        >{sketchPath ? "redraw blueprint" : "draw blueprint"}</button
      >
      {#if error}<span class="label err">{error}</span>{/if}
    {/if}
  </div>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .frame {
    aspect-ratio: 1;
    border: var(--border);
    border-radius: var(--radius);
    background: #fff;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  :global(:root[data-theme="dark"]) .frame {
    background: #0e0e0e;
  }
  .frame img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .controls {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 20px;
  }
  .err {
    color: var(--accent);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
