<script lang="ts">
  import { toast } from "$lib/stores/toast.svelte";
</script>

<div class="toasts" aria-live="polite">
  {#each toast.list as t (t.id)}
    <button class="toast mono" onclick={() => toast.dismiss(t.id)}>{t.text}</button>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    inset-inline-start: calc(var(--sidebar-w) + var(--space-4));
    bottom: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    z-index: 50;
    max-width: 520px;
  }
  .toast {
    text-align: start;
    background: var(--ink);
    color: var(--paper);
    border: 0;
    border-radius: var(--radius);
    padding: 8px 12px;
    cursor: pointer;
    user-select: text;
    -webkit-user-select: text;
  }
</style>
