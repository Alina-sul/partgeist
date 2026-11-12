<script lang="ts">
  // Small colour square pinned to the top inline-end corner of a positioned parent.
  let { color }: { color: string | null } = $props();
</script>

{#if color}
  <span class="swatch" style:background={color} title={color}></span>
{/if}

<style>
  .swatch {
    position: absolute;
    top: 8px;
    inset-inline-end: 8px;
    width: 14px;
    height: 14px;
    border: var(--border);
    border-radius: var(--radius);
  }
</style>
