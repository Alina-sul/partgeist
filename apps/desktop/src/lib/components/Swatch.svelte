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
    width: 22px;
    height: 22px;
    border: var(--border);
  }
</style>
