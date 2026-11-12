<script lang="ts">
  import {
    adjustCount,
    buildsUsingItem,
    categoryTrail,
    deleteItem,
    getItem,
    requestSketch,
    updateItem,
    type BuildUsage,
  } from "$lib/api";
  import BuildPicker from "$lib/components/BuildPicker.svelte";
  import ChatDrawer from "$lib/components/ChatDrawer.svelte";
  import Confirm from "$lib/components/Confirm.svelte";
  import CountControl from "$lib/components/CountControl.svelte";
  import DeepDive from "$lib/components/DeepDive.svelte";
  import ImagePanel from "$lib/components/ImagePanel.svelte";
  import ItemEditForm from "$lib/components/ItemEditForm.svelte";
  import NotesSection from "$lib/components/NotesSection.svelte";
  import Section from "$lib/components/Section.svelte";
  import { sections } from "$lib/stores/sections.svelte";
  import { buildStatusLabel } from "$lib/format";
  import { categoryLabel } from "$lib/i18n/categories";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { href, navigate, router } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Crumb, Item, ItemDraft } from "$lib/types";

  const id = $derived(router.current.params.id ?? "");
  let item = $state<Item | null>(null);
  let trail = $state<Crumb[]>([]);
  let usage = $state<BuildUsage[]>([]);
  let editing = $state(false);
  let confirmDelete = $state(false);
  let chatOpen = $state(false);
  let notesKey = $state(0);

  async function load() {
    const it = await run(getItem(id));
    if (!it) return;
    item = it;
    const [t, u] = await Promise.all([run(categoryTrail(it.categoryId)), run(buildsUsingItem(id))]);
    if (t) {
      trail = t;
      ui.setCrumbs([...t, { id: `#/i/${it.id}`, name: it.title }]);
    }
    if (u) usage = u;
  }

  $effect(() => {
    void id;
    editing = false;
    chatOpen = false;
    seenSketch = undefined;
    void load();
  });

  // Blueprint jobs for this item: show progress, reload once a drawing lands.
  const sketchJobs = $derived(jobs.all.filter((j) => j.kind === "sketch" && j.itemId === id));
  const sketchPending = $derived(
    sketchJobs.some((j) => j.status === "queued" || j.status === "running"),
  );
  const sketchError = $derived(
    sketchPending ? null : (sketchJobs.find((j) => j.status === "failed")?.error ?? null),
  );
  let seenSketch = $state<string | null | undefined>(undefined);
  $effect(() => {
    const done = sketchJobs.find((j) => j.status === "done");
    const key = done ? `${done.id}:${done.updatedAt}` : null;
    if (seenSketch === undefined) seenSketch = key;
    else if (key !== seenSketch) {
      seenSketch = key;
      if (key) void load();
    }
  });

  async function redraw() {
    const j = await run(requestSketch(id));
    if (j) jobs.put(j);
  }

  $effect(() => {
    const onkey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        chatOpen = false;
        editing = false;
        confirmDelete = false;
      }
    };
    window.addEventListener("keydown", onkey);
    return () => window.removeEventListener("keydown", onkey);
  });

  async function changeCount(delta: number) {
    const it = await run(adjustCount(id, delta));
    if (it) {
      item = it;
      await categories.refresh();
    }
  }

  async function save(draft: ItemDraft) {
    const it = await run(updateItem(id, draft));
    if (it) {
      editing = false;
      await categories.refresh();
      await load();
    }
  }

  async function remove() {
    const r = await run(deleteItem(id));
    if (r !== undefined) {
      await categories.refresh();
      navigate(item ? `/c/${item.categoryId}` : "/");
    }
  }
</script>

{#if item}
  <div class="page item">
    <div class="cols">
      <div class="left">
        <ImagePanel
          sketchPath={item.sketchPath}
          color={item.color}
          pending={sketchPending}
          error={sketchError}
          onredraw={redraw}
        />
      </div>

      <div class="right">
        {#if editing}
          <ItemEditForm {item} onsave={save} oncancel={() => (editing = false)} />
        {:else}
          <header class="head">
            <div class="trail mono">
              {#each trail as c, i (c.id)}
                {#if i > 0}<span class="sep">{i18n.dir === "rtl" ? "‹" : "›"}</span>{/if}
                <a href={href(`/c/${c.id}`)}>{categoryLabel(c.name)}</a>
              {/each}
              <span class="spacer"></span>
              <button class="link" onclick={() => sections.collapseAll("item")}
                >{t("tree.collapseAll")}</button
              >
              <button class="link" onclick={() => sections.expandAll("item")}
                >{t("tree.expandAll")}</button
              >
            </div>
            <h1 dir="auto">{item.title}</h1>
            {#if item.partNumber}<div class="mono pn">{item.partNumber}</div>{/if}
          </header>

          <div class="countrow">
            <CountControl value={item.count} onchange={changeCount} />
            <span class="label">{t("item.inStock")}</span>
            <span class="spacer"></span>
            <button class="btn" onclick={() => (chatOpen = true)}>{t("item.chat")}</button>
            <button class="link" onclick={() => (editing = true)}>{t("common.edit")}</button>
            {#if confirmDelete}
              <Confirm
                message={t("item.deleteQ")}
                onconfirm={remove}
                oncancel={() => (confirmDelete = false)}
              />
            {:else}
              <button class="link" onclick={() => (confirmDelete = true)}>{t("tree.delete")}</button
              >
            {/if}
          </div>

          <Section page="item" id="what" title={t("field.whatItIs")}>
            <p class="prose" dir="auto">{item.description}</p>
          </Section>

          {#if item.usedFor}
            <Section page="item" id="usedFor" title={t("field.usedFor")}>
              <p class="prose" dir="auto">{item.usedFor}</p>
            </Section>
          {/if}

          <Section page="item" id="builds" title={t("item.usedIn")}>
            {#if usage.length}
              <ul class="builds">
                {#each usage as u (u.build.id)}
                  <li>
                    <a href={href(`/builds/${u.build.id}`)} dir="auto">{u.build.name}</a>
                    <span class="mono muted">{`×${u.quantity}`}</span>
                    <span class="label">{buildStatusLabel(u.build.status)}</span>
                  </li>
                {/each}
              </ul>
            {:else}
              <p class="muted small">{t("item.notUsed")}</p>
            {/if}
            <BuildPicker itemId={id} onadded={load} />
          </Section>

          <hr class="hr" />
          <Section page="item" id="notes" title={t("notes.label")}>
            <NotesSection itemId={id} refreshKey={notesKey} heading={false} />
          </Section>
          <hr class="hr" />
          <Section page="item" id="deep" title={t("deep.label")}>
            <DeepDive itemId={id} text={item.deepDive} onready={load} heading={false} />
          </Section>
        {/if}
      </div>
    </div>
  </div>

  {#if chatOpen}
    <ChatDrawer
      itemId={id}
      title={item.title}
      onclose={() => (chatOpen = false)}
      onnoteadded={() => notesKey++}
    />
  {/if}
{:else}
  <div class="page"><p class="muted mono">{t("common.loading")}</p></div>
{/if}

<style>
  .cols {
    display: grid;
    grid-template-columns: minmax(260px, 40%) 1fr;
    gap: var(--space-7);
    align-items: start;
  }
  .left {
    position: sticky;
    top: var(--space-5);
  }
  .right {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    min-width: 0;
  }
  .head {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .trail {
    font-size: var(--size-0);
    display: flex;
    gap: 8px;
  }
  .trail a {
    color: var(--ink-3);
    text-decoration: none;
  }
  .trail a:hover {
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .sep {
    color: var(--ink-3);
  }
  .pn {
    color: var(--ink-2);
  }
  .countrow {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .spacer {
    flex: 1;
  }
  .builds {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .builds a {
    text-decoration: none;
  }
  .builds a:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .small {
    font-size: var(--size-1);
  }
</style>
