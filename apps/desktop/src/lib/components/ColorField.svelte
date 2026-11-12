<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";

  // Optional part colour: a native picker plus a "clear" link that sends null.
  let { value = $bindable() }: { value: string | null } = $props();
</script>

<div class="field">
  <span class="label">{t("field.color")}</span>
  <div class="row">
    <input
      type="color"
      value={value ?? "#808080"}
      oninput={(e) => (value = (e.currentTarget as HTMLInputElement).value)}
      aria-label={t("field.color")}
    />
    {#if value}
      <span class="mono muted">{value}</span>
      <button class="link" type="button" onclick={() => (value = null)}
        >{t("field.colorClear")}</button
      >
    {:else}
      <span class="mono muted">—</span>
    {/if}
  </div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  input[type="color"] {
    width: 36px;
    height: 24px;
    padding: 0;
    border: var(--border);
    border-radius: var(--radius);
    background: none;
    cursor: pointer;
  }
</style>
