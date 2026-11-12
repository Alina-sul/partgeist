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
  import Section from "$lib/components/Section.svelte";
  import { sections } from "$lib/stores/sections.svelte";
  import { buildStatusLabel } from "$lib/format";
  import { i18n, t } from "$lib/i18n/index.svelte";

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
      { id: "#/builds", name: t("builds.title") },
      { id: `#/builds/${b.id}`, name: b.name },
    ]);
    const li = await run(listBuildItems(id));
    if (li) items = li;
  }

  $effect(() => {
    void id;
    void i18n.lang;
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
        <input class="input" dir="auto" bind:value={name} required />
        <input
          class="input"
          dir="auto"
          bind:value={description}
          placeholder={t("build.descPlaceholder")}
        />
        <div class="row">
          <button class="btn btn-primary" type="submit">{t("common.save")}</button>
          <button class="btn btn-quiet" type="button" onclick={() => (editing = false)}
            >{t("common.cancel")}</button
          >
        </div>
      </form>
    {:else}
      <div class="page-head">
        <div>
          <div class="label" class:ok={built}>{buildStatusLabel(build.status)}</div>
          <h1 dir="auto">{build.name}</h1>
        </div>
        <div class="row">
          <button class="link" onclick={() => sections.collapseAll("build")}
            >{t("tree.collapseAll")}</button
          >
          <button class="link" onclick={() => sections.expandAll("build")}
            >{t("tree.expandAll")}</button
          >
          {#if built}
            <button class="btn" onclick={() => setStatus("planned")}>{t("build.reopen")}</button>
          {:else if confirmBuilt}
            <Confirm
              message={t("build.markBuiltQ")}
              confirmLabel={t("build.markBuilt")}
              onconfirm={() => setStatus("built")}
              oncancel={() => (confirmBuilt = false)}
            />
          {:else}
            <button class="btn btn-primary" onclick={() => (confirmBuilt = true)}>
              {t("build.markBuilt")}
            </button>
          {/if}
          <button class="link" onclick={() => (editing = true)}>{t("common.edit")}</button>
          {#if confirmDelete}
            <Confirm
              message={t("build.deleteQ")}
              onconfirm={remove}
              oncancel={() => (confirmDelete = false)}
            />
          {:else}
            <button class="link" onclick={() => (confirmDelete = true)}>{t("tree.delete")}</button>
          {/if}
        </div>
      </div>
    {/if}

    {#if build.description}
      <Section page="build" id="desc" title={t("build.description")}>
        <p class="desc" dir="auto">{build.description}</p>
      </Section>
      <hr class="hr" />
    {/if}

    <Section page="build" id="parts" title={t("build.parts")}>
      {#if built}
        <p class="muted small">{t("build.builtNote")}</p>
      {/if}
      {#if items.length === 0}
        <p class="muted">{t("build.empty")}</p>
      {:else}
        <table class="parts">
          <tbody>
            {#each items as bi (bi.item.id)}
              <tr>
                <td><a href={href(`/i/${bi.item.id}`)} dir="auto">{bi.item.title}</a></td>
                <td class="mono muted">{bi.item.partNumber ?? ""}</td>
                <td class="mono muted">{t("build.have", { n: bi.item.count })}</td>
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
                    <button class="link" onclick={() => setQty(bi.item.id, 0)}
                      >{t("common.remove")}</button
                    >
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
          placeholder={t("build.searchPlaceholder")}
          bind:value={q}
          oninput={search}
          disabled={built}
        />
        {#if hits.length}
          <ul class="hits">
            {#each hits as h (h.id)}
              <li>
                <button class="hit" onclick={() => add(h.id)}
                  ><span dir="auto">{h.title}</span>
                  <span class="mono muted">{h.partNumber ?? ""}</span></button
                >
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    </Section>
  </div>
{:else}
  <div class="page"><p class="muted mono">{t("common.loading")}</p></div>
{/if}

<style>
  .desc {
    color: var(--ink-2);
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
    padding-block: var(--space-2);
    padding-inline: 0 var(--space-2);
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
    text-align: start;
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
