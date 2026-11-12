<script lang="ts">
  import {
    deleteBuild,
    getBuild,
    listBuildItems,
    searchItems,
    setBuildItem,
    setBuildStatus,
    updateBuild,
  } from "$lib/api";
  import Confirm from "$lib/components/Confirm.svelte";
  import { href, navigate, router } from "$lib/router.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Build, BuildItem, ItemSummary } from "$lib/types";

  const id = $derived(router.current.params.id ?? "");
  let build = $state<Build | null>(null);
  let items = $state<BuildItem[]>([]);
  let editing = $state(false);
  let name = $state("");
  let description = $state("");
  let confirmDelete = $state(false);
  let confirmBuilt = $state(false);
  let q = $state("");
  const built = $derived(build?.status === "built");
  let hits = $state<ItemSummary[]>([]);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function load() {
    const b = await run(getBuild(id));
    if (!b) return;
    build = b;
    name = b.name;
    description = b.description;
    ui.setCrumbs([
      { id: "#/builds", name: "Builds" },
      { id: `#/builds/${b.id}`, name: b.name },
    ]);
    const li = await run(listBuildItems(id));
    if (li) items = li;
  }

  $effect(() => {
    void id;
    void load();
  });

  async function save(e: Event) {
    e.preventDefault();
    const b = await run(updateBuild(id, name.trim(), description.trim()));
    if (b) {
      editing = false;
      await load();
    }
  }

  async function remove() {
    const r = await run(deleteBuild(id));
    if (r !== undefined) navigate("/builds");
  }

  async function setStatus(status: "planned" | "built") {
    confirmBuilt = false;
    const b = await run(setBuildStatus(id, status));
    if (b) await load();
  }

  async function setQty(itemId: string, qty: number) {
    await run(setBuildItem(id, itemId, Math.max(0, Math.round(qty))));
    await load();
  }

  function search() {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      if (!q.trim()) return (hits = []);
      const r = await run(searchItems(q.trim()));
      hits = (r ?? []).filter((h) => !items.some((bi) => bi.item.id === h.id)).slice(0, 8);
    }, 180);
  }

  async function add(itemId: string) {
    await setQty(itemId, 1);
    q = "";
    hits = [];
  }
</script>

{#if build}
  <div class="page">
    {#if editing}
      <form class="edit" onsubmit={save}>
        <input class="input" bind:value={name} required />
        <input class="input" bind:value={description} placeholder="Description" />
        <div class="row">
          <button class="btn btn-primary" type="submit">Save</button>
          <button class="btn btn-quiet" type="button" onclick={() => (editing = false)}
            >Cancel</button
          >
        </div>
      </form>
    {:else}
      <div class="page-head">
        <div>
          <div class="label" class:ok={built}>{build.status}</div>
          <h1>{build.name}</h1>
          {#if build.description}<p class="desc">{build.description}</p>{/if}
        </div>
        <div class="row">
          {#if built}
            <button class="btn" onclick={() => setStatus("planned")}>Reopen</button>
          {:else if confirmBuilt}
            <Confirm
              message="Mark as built? Its parts are taken out of stock."
              confirmLabel="Mark as built"
              onconfirm={() => setStatus("built")}
              oncancel={() => (confirmBuilt = false)}
            />
          {:else}
            <button class="btn btn-primary" onclick={() => (confirmBuilt = true)}>
              Mark as built
            </button>
          {/if}
          <button class="link" onclick={() => (editing = true)}>edit</button>
          {#if confirmDelete}
            <Confirm
              message="Delete this build? Parts stay in the catalogue."
              onconfirm={remove}
              oncancel={() => (confirmDelete = false)}
            />
          {:else}
            <button class="link" onclick={() => (confirmDelete = true)}>delete</button>
          {/if}
        </div>
      </div>
    {/if}

    <div class="label">Parts</div>
    {#if built}
      <p class="muted small">Built: parts are out of stock. Reopen to change the list.</p>
    {/if}
    {#if items.length === 0}
      <p class="muted">No parts yet. Search below to add some.</p>
    {:else}
      <table class="parts">
        <tbody>
          {#each items as bi (bi.item.id)}
            <tr>
              <td><a href={href(`/i/${bi.item.id}`)}>{bi.item.title}</a></td>
              <td class="mono muted">{bi.item.partNumber ?? ""}</td>
              <td class="mono muted">have {bi.item.count}</td>
              <td class="qty">
                <input
                  class="input mono"
                  type="number"
                  min="0"
                  value={bi.quantity}
                  disabled={built}
                  onchange={(e) =>
                    setQty(bi.item.id, Number((e.currentTarget as HTMLInputElement).value))}
                />
              </td>
              <td>
                {#if !built}
                  <button class="link" onclick={() => setQty(bi.item.id, 0)}>remove</button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}

    <div class="add" class:disabled={built}>
      <input
        class="input"
        placeholder="Add a part: search your catalogue…"
        bind:value={q}
        oninput={search}
        disabled={built}
      />
      {#if hits.length}
        <ul class="hits">
          {#each hits as h (h.id)}
            <li>
              <button class="hit" onclick={() => add(h.id)}
                >{h.title} <span class="mono muted">{h.partNumber ?? ""}</span></button
              >
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </div>
{:else}
  <div class="page"><p class="muted mono">Loading…</p></div>
{/if}

<style>
  .desc {
    color: var(--ink-2);
    margin-top: var(--space-2);
  }
  .ok {
    color: var(--ok);
  }
  .small {
    font-size: var(--size-1);
    margin-top: var(--space-2);
  }
  .add.disabled {
    opacity: 0.5;
  }
  .edit {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-bottom: var(--space-6);
    max-width: 560px;
  }
  .row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }
  .parts {
    width: 100%;
    border-collapse: collapse;
    margin-top: var(--space-3);
  }
  .parts td {
    padding: var(--space-2) var(--space-2) var(--space-2) 0;
    border-bottom: var(--border-soft);
    font-size: var(--size-1);
  }
  .parts a {
    text-decoration: none;
  }
  .parts a:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .qty input {
    width: 72px;
  }
  .add {
    margin-top: var(--space-6);
    max-width: 560px;
    position: relative;
  }
  .hits {
    list-style: none;
    margin: 0;
    padding: 0;
    border: var(--border);
    border-top: 0;
    background: var(--paper);
  }
  .hit {
    width: 100%;
    text-align: left;
    background: none;
    border: 0;
    padding: 8px 10px;
    cursor: pointer;
    font-size: var(--size-1);
  }
  .hit:hover {
    background: var(--paper-2);
  }
</style>
