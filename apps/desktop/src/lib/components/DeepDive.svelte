<script lang="ts">
  import { requestDeepDive } from "$lib/api";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { stream } from "$lib/stores/stream.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import Markdown from "./Markdown.svelte";

  interface Props {
    itemId: string;
    text: string | null;
    onready: () => void;
  }
  let { itemId, text, onready }: Props = $props();

  let jobId = $state<string | null>(null);
  const job = $derived(jobId ? jobs.get(jobId) : undefined);
  const pending = $derived(job ? job.status === "queued" || job.status === "running" : false);
  const partial = $derived(jobId ? stream.get(jobId) : "");

  $effect(() => {
    if (job?.status === "done") {
      jobId = null;
      onready();
    }
  });

  async function ask() {
    const j = await run(requestDeepDive(itemId));
    if (j) {
      jobs.put(j);
      jobId = j.id;
    }
  }
</script>

<section>
  <div class="head">
    <div class="label">In depth</div>
    {#if text}
      <button class="link" onclick={ask} disabled={pending}>regenerate</button>
    {/if}
  </div>
  {#if text}
    <Markdown source={text} />
  {:else if pending && partial}
    <Markdown source={partial} />
    <p class="muted pulse mono">Claude is writing…</p>
  {:else if pending}
    <p class="muted pulse mono">Claude is writing…</p>
  {:else if job?.status === "failed"}
    <p class="muted mono">Failed: {job.error}</p>
    <button class="btn" onclick={ask}>Try again</button>
  {:else}
    <p class="muted">
      A longer explanation: how it works, what the specs mean, a first experiment. Generated once,
      kept forever.
    </p>
    <button class="btn" onclick={ask}>Explain in depth</button>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    align-items: flex-start;
  }
  .head {
    display: flex;
    gap: var(--space-4);
    align-items: baseline;
    width: 100%;
  }
  p {
    font-size: var(--size-1);
  }
</style>
