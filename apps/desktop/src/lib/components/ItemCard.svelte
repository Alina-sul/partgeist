<script lang="ts">
  import { fileUrl } from "$lib/api";
  import { t } from "$lib/i18n/index.svelte";
  import { plain } from "$lib/richtext";
  import { href } from "$lib/router.svelte";
  import type { ItemSummary } from "$lib/types";
  import Swatch from "./Swatch.svelte";

  let { item }: { item: ItemSummary } = $props();
  const sketch = $derived(item.sketchPath ? fileUrl(item.sketchPath) : null);
</script>

<a class="card item-card" href={href(`/i/${item.id}`)}>
  <div class="art">
    {#if sketch}
      <img class="sketch" src={sketch} alt="" loading="lazy" />
    {:else}
      <span class="label">{t("image.none")}</span>
    {/if}
    <Swatch color={item.color} />
  </div>
  <div class="body">
    <div class="row">
      <h3 class="title" dir="auto">{item.title}</h3>
      <span class="mono count">{`×${item.count}`}</span>
    </div>
    {#if item.partNumber}
      <div class="mono pn">{item.partNumber}</div>
    {/if}
    {#if item.excerpt}
      <p class="excerpt" dir="auto">{plain(item.excerpt)}</p>
    {/if}
  </div>
</a>

<style>
  .item-card {
    display: flex;
    flex-direction: column;
    text-decoration: none;
    overflow: hidden;
    transition: border-color var(--dur);
  }
  .item-card:hover .title {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .art {
    position: relative;
    aspect-ratio: 4 / 3;
    background: #fff;
    border-bottom: var(--border);
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  :global(:root[data-theme="dark"]) .art {
    background: #000;
  }
  /* Absolute so the box is definite in WebKit: a percentage height inside a
     grid cell sized by aspect-ratio can resolve to auto and overflow downward. */
  .art img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .body {
    padding: var(--space-3) var(--space-4) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
  }
  .title {
    font-size: 20px;
    font-weight: 500;
  }
  .count {
    color: var(--ink-2);
    flex-shrink: 0;
  }
  .pn {
    color: var(--ink-3);
    font-size: var(--size-0);
  }
  .excerpt {
    color: var(--ink-2);
    font-size: var(--size-1);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    margin-top: 2px;
  }
</style>
