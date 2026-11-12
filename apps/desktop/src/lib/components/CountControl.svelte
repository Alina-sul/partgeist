<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    value: number;
    onchange: (delta: number) => void;
  }
  let { value, onchange }: Props = $props();
</script>

<div class="count mono">
  <button onclick={() => onchange(-1)} disabled={value <= 0} aria-label={t("item.fewer")}>−</button>
  <span class="n">{value}</span>
  <button onclick={() => onchange(1)} aria-label={t("item.more")}>+</button>
</div>

<style>
  .count {
    display: inline-flex;
    align-items: center;
    border: var(--border);
    border-radius: var(--radius);
  }
  button {
    border: 0;
    background: none;
    width: 36px;
    height: 36px;
    font-size: var(--size-3);
    cursor: pointer;
    color: var(--ink-2);
  }
  button:hover:not(:disabled) {
    color: var(--ink);
    background: var(--paper-2);
  }
  button:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .n {
    min-width: 48px;
    text-align: center;
    font-size: var(--size-3);
    border-left: var(--border);
    border-right: var(--border);
    line-height: 36px;
  }
</style>
