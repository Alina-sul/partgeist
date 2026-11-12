<script lang="ts">
  import { categories } from "$lib/stores/categories.svelte";

  interface Props {
    value: string;
    /** Optional first option shown when value is "" (e.g. Claude's suggested path). */
    suggestion?: string | null;
  }
  let { value = $bindable(), suggestion = null }: Props = $props();
  const options = $derived(categories.options());
</script>

<select class="select mono" bind:value>
  {#if suggestion}
    <option value="">{suggestion} (suggested)</option>
  {/if}
  {#each options as o (o.id)}
    <option value={o.id}>{"  ".repeat(o.depth)}{o.label.split(" / ").at(-1)}</option>
  {/each}
</select>
