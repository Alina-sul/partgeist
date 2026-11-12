<script lang="ts">
  import type { ItemSummary } from "$lib/types";
  import ItemCard from "./ItemCard.svelte";

  let { items, empty = "Nothing here yet." }: { items: ItemSummary[]; empty?: string } = $props();
</script>

{#if items.length === 0}
  <p class="muted">{empty}</p>
{:else}
  <div class="grid-3">
    {#each items as item (item.id)}
      <ItemCard {item} />
    {/each}
  </div>
{/if}
