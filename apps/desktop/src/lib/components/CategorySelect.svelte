<script lang="ts">
  import { categoryLabel } from "$lib/i18n/categories";
  import { t } from "$lib/i18n/index.svelte";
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
    <option value="">{suggestion} {t("review.suggested")}</option>
  {/if}
  {#each options as o (o.id)}
    <option value={o.id}
      >{"  ".repeat(o.depth)}{categoryLabel(o.label.split(" / ").at(-1) ?? "", o.nameHe)}</option
    >
  {/each}
</select>
