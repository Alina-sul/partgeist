<script lang="ts">
  import type { JobStatus } from "$lib/types";
  let { status }: { status: JobStatus } = $props();
</script>

<span class="dot {status}" class:pulse={status === "running"} title={status}></span>

<style>
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--line-soft);
    vertical-align: middle;
  }
  .running {
    background: var(--accent);
  }
  .done {
    background: var(--ok);
  }
  .failed {
    background: var(--warn);
  }
</style>
