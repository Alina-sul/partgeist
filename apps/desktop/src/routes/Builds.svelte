<script lang="ts">
  import { createBuild, listBuilds } from "$lib/api";
  import { buildStatusLabel } from "$lib/format";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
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
    void i18n.lang;
    void jobs.textVersion;
    ui.setCrumbs([{ id: "#/builds", name: t("builds.title") }]);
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
    <h1>{t("builds.title")}</h1>
    <span class="label">{t("builds.subtitle")}</span>
  </div>

  <form class="new" onsubmit={create}>
    <input class="input" placeholder={t("builds.newPlaceholder")} bind:value={name} />
    <input class="input" placeholder={t("builds.descPlaceholder")} bind:value={description} />
    <button class="btn" type="submit" disabled={!name.trim()}>{t("common.create")}</button>
  </form>

  {#if builds.length === 0}
    <p class="muted">{t("builds.empty")}</p>
  {:else}
    <ul class="list">
      {#each builds as b (b.id)}
        <li>
          <a class="row" href={href(`/builds/${b.id}`)}>
            <h3 dir="auto">{b.name}</h3>
            <span class="desc" dir="auto">{b.description}</span>
            <span class="mono muted"
              >{i18n.n("builds.part", "builds.parts", Number(b.itemCount))}</span
            >
            <span class="label" class:built={b.status === "built"}
              >{buildStatusLabel(b.status)}</span
            >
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
