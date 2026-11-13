<script lang="ts">
  import { fileUrl } from "$lib/api";
  import { t } from "$lib/i18n/index.svelte";
  import Swatch from "./Swatch.svelte";

  interface Props {
    sketchPath: string | null;
    color?: string | null;
    /** A sketch job is queued or running for this item. */
    pending: boolean;
    error?: string | null;
    onredraw: () => void;
  }
  let { sketchPath, color = null, pending, error = null, onredraw }: Props = $props();

  // Cache-bust so a redrawn blueprint at the same path replaces the old one.
  const src = $derived(sketchPath ? `${fileUrl(sketchPath)}?v=${Date.now()}` : null);
</script>

<div class="panel">
  <div class="frame">
    {#if src}
      <img class="sketch" {src} alt="" />
    {:else if pending}
      <span class="label pulse">{t("image.drawing")}</span>
    {:else}
      <span class="label">{t("image.none")}</span>
    {/if}
    <Swatch {color} />
  </div>
  <div class="controls">
    {#if pending}
      <span class="label pulse">{sketchPath ? t("image.redrawing") : t("image.claudeDrawing")}</span
      >
    {:else}
      <button class="link" onclick={onredraw}
        >{sketchPath ? t("image.redraw") : t("image.draw")}</button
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
    position: relative;
    aspect-ratio: 1;
    border: var(--border);
    border-radius: var(--radius);
    background: #fff;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  :global(:root[data-theme="dark"]) .frame {
    background: #000;
  }
  /* Absolute for the same WebKit reason as the card: a definite box, drawing centred. */
  .frame img {
    position: absolute;
    inset: 0;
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
