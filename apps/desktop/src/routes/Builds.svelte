<script lang="ts">
  import { createBuild, listBuilds } from "$lib/api";
  import { href } from "$lib/router.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Build } from "$lib/types";

  let builds = $state<Build[]>([]);
  let name = $state("");
  let description = $state("");

  async function load() {
    const b = await run(listBuilds());
    if (b) builds = b;
  }

  $effect(() => {
    ui.setCrumbs([{ id: "#/builds", name: "Builds" }]);
    void load();
  });

  async function create(e: Event) {
    e.preventDefault();
    if (!name.trim()) return;
    const b = await run(createBuild(name.trim(), description.trim()));
    if (b) {
      name = "";
      description = "";
      await load();
    }
  }
</script>

<div class="page">
  <div class="page-head">
    <h1>Builds</h1>
    <span class="label">machines and projects your parts go into</span>
  </div>

  <form class="new" onsubmit={create}>
    <input class="input" placeholder="New build, e.g. Atari punk console" bind:value={name} />
    <input class="input" placeholder="What it is (optional)" bind:value={description} />
    <button class="btn" type="submit" disabled={!name.trim()}>Create</button>
  </form>

  {#if builds.length === 0}
    <p class="muted">No builds yet. Create one, then add parts to it from their pages.</p>
  {:else}
    <ul class="list">
      {#each builds as b (b.id)}
        <li>
          <a class="row" href={href(`/builds/${b.id}`)}>
            <h3>{b.name}</h3>
            <span class="desc">{b.description}</span>
            <span class="mono muted"
              >{Number(b.itemCount)} part{Number(b.itemCount) === 1 ? "" : "s"}</span
            >
            <span class="label" class:built={b.status === "built"}>{b.status}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .new {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    gap: var(--space-2);
    margin-bottom: var(--space-6);
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    border-top: var(--border);
  }
  .row {
    display: grid;
    grid-template-columns: 1fr 2fr auto auto;
    gap: var(--space-4);
    align-items: baseline;
    padding: var(--space-4) 0;
    border-bottom: var(--border-soft);
    text-decoration: none;
  }
  .row:hover h3 {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .desc {
    color: var(--ink-2);
    font-size: var(--size-1);
  }
  .built {
    color: var(--ok);
  }
</style>
