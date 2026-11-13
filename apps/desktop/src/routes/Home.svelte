<script lang="ts">
  import { askCatalogue, getItem, recentItems, retryJob, searchItems } from "$lib/api";
  import ItemGrid from "$lib/components/ItemGrid.svelte";
  import Markdown from "$lib/components/Markdown.svelte";
  import SearchBar from "$lib/components/SearchBar.svelte";
  import { usd } from "$lib/format";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { router } from "$lib/router.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Item, ItemSummary } from "$lib/types";

  const q = $derived(router.current.query.get("q")?.trim() ?? "");
  let items = $state<ItemSummary[]>([]);
  let loading = $state(false);

  let askJobId = $state<string | null>(null);
  let askItems = $state<ItemSummary[]>([]);
  const askJob = $derived(askJobId ? jobs.get(askJobId) : undefined);
  const askPending = $derived(askJob?.status === "queued" || askJob?.status === "running");
  const askOutput = $derived(
    askJob?.status === "done" && askJob.output?.type === "ask" ? askJob.output : null,
  );

  $effect(() => {
    ui.setCrumbs(q ? [{ id: "#/", name: t("home.searchCrumb", { q }) }] : []);
    void i18n.lang;
    void jobs.textVersion;
    loading = true;
    askJobId = null;
    const query = q;
    void run(query ? searchItems(query) : recentItems(12)).then((r) => {
      if (r) items = r;
      loading = false;
    });
  });

  const summary = (it: Item): ItemSummary => ({
    id: it.id,
    categoryId: it.categoryId,
    title: it.title,
    partNumber: it.partNumber,
    count: it.count,
    sketchPath: it.sketchPath,
    color: it.color,
    excerpt: it.description.slice(0, 140),
  });

  $effect(() => {
    const ids = askOutput?.itemIds ?? [];
    askItems = [];
    if (ids.length === 0) return;
    void Promise.all(ids.map((id) => run(getItem(id)))).then((found) => {
      askItems = found.filter((it): it is Item => it !== undefined).map(summary);
    });
  });

  $effect(() => {
    if (askJob?.status === "failed") toast.error(askJob.error ?? t("home.askFailed"));
  });

  async function ask() {
    if (!q || askPending) return;
    const j = await run(askCatalogue(q));
    if (j) {
      jobs.put(j);
      askJobId = j.id;
    }
  }

  async function retry() {
    if (!askJobId) return;
    const j = await run(retryJob(askJobId));
    if (j) jobs.put(j);
  }
</script>

<div class="page home">
  <div class="hero" class:compact={!!q}>
    <SearchBar large placeholder={t("home.placeholder")} onask={ask} />
    <p class="label hint">{t("home.hint")}</p>
  </div>

  <div class="section">
    <div class="label head">
      {#if q}
        {i18n.n("home.result", "home.results", items.length)}
      {:else}
        {t("home.recent")}
      {/if}
    </div>
    {#if loading && items.length === 0}
      <p class="muted mono">{t("common.loading")}</p>
    {:else}
      <ItemGrid {items} empty={q ? t("home.emptySearch") : t("home.emptyCatalogue")} />
    {/if}
  </div>

  {#if q}
    <div class="ask">
      {#if askOutput}
        <section class="answer">
          <div class="label" dir="auto">{t("home.askLabel", { q: askOutput.question })}</div>
          <Markdown source={askOutput.answer} />
          {#if askItems.length}
            <div class="label">{t("home.mentions")}</div>
            <ItemGrid items={askItems} />
          {/if}
          <div class="row">
            <span class="label cost">{usd(askJob?.costUsd)}</span>
            <button class="link" onclick={ask}>{t("home.askAgain")}</button>
          </div>
        </section>
      {:else if askPending}
        <p class="muted mono pulse">{t("home.reading")}</p>
      {:else if askJob?.status === "failed"}
        <p class="muted">
          {t("home.askFailed")}
          <button class="link" onclick={retry}>{t("common.retry")}</button>
        </p>
      {:else}
        <p class="muted">
          {t("home.notFinding")}
          <button class="link strong" onclick={ask}>{t("home.askClaude")}</button>
          {t("home.askTail")}
          <span class="label">{t("home.cmdEnter")}</span>
        </p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .hero {
    padding: var(--space-7) 0 var(--space-6);
    max-width: 720px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    transition: padding var(--dur);
  }
  .hero.compact {
    padding-top: var(--space-4);
  }
  .hint {
    text-align: center;
  }
  .head {
    margin-bottom: var(--space-4);
  }
  .ask {
    margin-top: var(--space-6);
    font-size: var(--size-1);
  }
  .ask .label {
    margin-inline-start: var(--space-2);
  }
  .strong {
    font-weight: 600;
  }
  .answer {
    border: var(--border);
    border-radius: var(--radius);
    padding: var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .answer .label {
    margin-inline-start: 0;
  }
  .row {
    display: flex;
    gap: var(--space-4);
    align-items: baseline;
  }
  .cost {
    font-size: 10px;
  }
</style>
