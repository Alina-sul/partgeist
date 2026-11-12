<script lang="ts">
  import { retryJob } from "$lib/api";
  import JobDot from "$lib/components/JobDot.svelte";
  import { kindLabel, relativeTime, usd } from "$lib/format";
  import { href } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";

  $effect(() => ui.setCrumbs([{ id: "#/activity", name: "Activity" }]));

  async function retry(id: string) {
    const j = await run(retryJob(id));
    if (j) jobs.put(j);
  }
</script>

<div class="page">
  <div class="page-head">
    <h1>Activity</h1>
    <span class="label">{jobs.active.length} running · every Claude call, with its cost</span>
  </div>

  {#if jobs.all.length === 0}
    <p class="muted">Nothing yet. Identifications, chats, deep dives and questions show up here.</p>
  {:else}
    <table class="jobs">
      <tbody>
        {#each jobs.all as j (j.id)}
          <tr>
            <td class="dot"><JobDot status={j.status} /></td>
            <td class="mono kind">{kindLabel[j.kind] ?? j.kind}</td>
            <td class="mono status">{j.status}</td>
            <td class="what">
              {#if j.itemId}<a href={href(`/i/${j.itemId}`)}>open item</a>{/if}
              {#if j.output?.type === "ask"}<span class="q prose">{j.output.question}</span>{/if}
              {#if j.status === "failed" && j.error}<span class="err prose">{j.error}</span>{/if}
            </td>
            <td class="mono muted">{usd(j.costUsd)}</td>
            <td class="mono muted when">{relativeTime(j.createdAt)}</td>
            <td>
              {#if j.status === "failed"}<button class="btn" onclick={() => retry(j.id)}
                  >Retry</button
                >{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  .jobs {
    width: 100%;
    border-collapse: collapse;
    border-top: var(--border);
  }
  td {
    padding: var(--space-3) var(--space-2) var(--space-3) 0;
    border-bottom: var(--border-soft);
    font-size: var(--size-1);
    vertical-align: top;
  }
  .dot {
    width: 20px;
  }
  .kind,
  .status {
    width: 90px;
    font-size: var(--size-0);
  }
  .what a {
    font-family: var(--font-mono);
    font-size: var(--size-0);
  }
  .q {
    display: block;
    color: var(--ink-2);
    font-size: var(--size-0);
  }
  .err {
    display: block;
    color: var(--warn);
    font-size: var(--size-0);
    margin-top: 4px;
  }
  .when {
    white-space: nowrap;
  }
</style>
