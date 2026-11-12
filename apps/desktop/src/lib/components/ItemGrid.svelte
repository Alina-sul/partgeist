<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import type { ItemSummary } from "$lib/types";
  import ItemCard from "./ItemCard.svelte";

  let { items, empty }: { items: ItemSummary[]; empty?: string } = $props();
</script>

{#if items.length === 0}
  <p class="muted">{empty ?? t("grid.empty")}</p>
{:else}
  <div class="grid-3">
    {#each items as item (item.id)}
      <ItemCard {item} />
    {/each}
  </div>
{/if}
