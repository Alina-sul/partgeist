<script lang="ts">
  import { save as saveDialog } from "@tauri-apps/plugin-dialog";
  import { openPath } from "@tauri-apps/plugin-opener";
  import { exportCatalogue, getSettings, saveSettings, usageTotals } from "$lib/api";
  import { usd } from "$lib/format";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { paths } from "$lib/stores/paths.svelte";
  import { theme, type ThemeMode } from "$lib/stores/theme.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { ExportFormat, Language, Settings, UsageTotals } from "$lib/types";

  let settings = $state<Settings | null>(null);
  let usage = $state<UsageTotals | null>(null);

  const models = [
    ["", t("settings.defaultModel")],
    ["sonnet", "Sonnet"],
    ["opus", "Opus"],
    ["haiku", "Haiku"],
  ] as const;

  $effect(() => {
    ui.setCrumbs([{ id: "#/settings", name: t("settings.title") }]);
    void run(getSettings()).then((s) => s && (settings = s));
    void run(usageTotals()).then((u) => u && (usage = u));
  });

  async function exportAs(format: ExportFormat) {
    const ext = format === "json" ? "json" : "csv";
    const path = await saveDialog({
      defaultPath: `partgeist-export.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!path) return;
    const r = await run(exportCatalogue(format, path));
    if (r !== undefined) toast.show(t("settings.exported", { path }));
  }

  /** Language applies as soon as it is picked, and is persisted right away. */
  async function switchLanguage(e: Event) {
    if (!settings) return;
    const lang = (e.currentTarget as HTMLSelectElement).value as Language;
    const s = await run(saveSettings({ ...settings, language: lang }));
    if (s) {
      settings = s;
      i18n.set(s.language);
    }
  }

  async function save(e: Event) {
    e.preventDefault();
    if (!settings) return;
    const s = await run(saveSettings(settings));
    if (s) {
      settings = s;
      await theme.set(s.theme as ThemeMode);
      i18n.set(s.language);
      toast.show(t("settings.saved"));
    }
  }
</script>

<div class="page settings">
  <div class="page-head"><h1>{t("settings.title")}</h1></div>

  {#if settings}
    <form class="form" onsubmit={save}>
      <label class="field">
        <span class="label">{t("settings.language")}</span>
        <select class="select mono" bind:value={settings.language} onchange={switchLanguage}>
          <option value="en">English</option>
          <option value="he">עברית</option>
        </select>
        <span class="label hint">{t("settings.languageHint")}</span>
      </label>

      <div class="label top">{t("settings.claude")}</div>
      <div class="two">
        <label class="field">
          <span class="label">{t("settings.modelAnalyze")}</span>
          <select class="select mono" bind:value={settings.modelAnalyze}>
            {#each models as [v, l] (v)}<option value={v}>{l}</option>{/each}
          </select>
          <span class="label hint">{t("settings.modelHint")}</span>
        </label>
        <label class="field">
          <span class="label">{t("settings.modelChat")}</span>
          <select class="select mono" bind:value={settings.modelChat}>
            {#each models as [v, l] (v)}<option value={v}>{l}</option>{/each}
          </select>
        </label>
      </div>
      <label class="check mono">
        <input type="checkbox" bind:checked={settings.chatWebTools} />
        {t("settings.webTools")}
      </label>
      <label class="field">
        <span class="label"
          >{t("settings.claudeBin")} <span class="muted">{t("settings.claudeBinHint")}</span></span
        >
        <input
          class="input mono"
          bind:value={settings.claudeBin}
          placeholder="/usr/local/bin/claude"
        />
      </label>

      <div class="label top">{t("settings.appearance")}</div>
      <label class="field">
        <span class="label">{t("settings.theme")}</span>
        <select class="select mono" bind:value={settings.theme}>
          <option value="system">{t("settings.followSystem")}</option>
          <option value="light">{t("settings.light")}</option>
          <option value="dark">{t("settings.dark")}</option>
        </select>
      </label>

      <div><button class="btn btn-primary" type="submit">{t("settings.save")}</button></div>
    </form>
  {/if}

  <hr class="hr" />

  <section class="usage">
    <div class="label">{t("settings.usage")}</div>
    {#if usage}
      <dl class="mono">
        <dt>{t("settings.calls")}</dt>
        <dd>{usage.jobs}</dd>
        <dt>{t("settings.cost")}</dt>
        <dd>{usd(usage.costUsd)}</dd>
        <dt>{t("settings.inputTokens")}</dt>
        <dd>{usage.inputTokens.toLocaleString()}</dd>
        <dt>{t("settings.outputTokens")}</dt>
        <dd>{usage.outputTokens.toLocaleString()}</dd>
      </dl>
    {/if}
    <p class="muted small">{t("settings.tokenNote")}</p>
  </section>

  <hr class="hr" />

  <section>
    <div class="label">{t("settings.export")}</div>
    <div class="row">
      <button class="btn" onclick={() => exportAs("json")}>{t("settings.exportJson")}</button>
      <button class="btn" onclick={() => exportAs("csv")}>{t("settings.exportCsv")}</button>
    </div>
    <p class="muted small">{t("settings.exportNote")}</p>
  </section>

  <hr class="hr" />

  <section>
    <div class="label">{t("settings.data")}</div>
    <p class="mono small">{paths.dir ?? "…"}</p>
    <button class="btn" onclick={() => paths.dir && run(openPath(paths.dir))}
      >{t("settings.openFolder")}</button
    >
  </section>
</div>

<style>
  .settings {
    max-width: 720px;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-4);
  }
  .check {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    font-size: var(--size-0);
    color: var(--ink-2);
  }
  .top {
    margin-top: var(--space-3);
  }
  .hint {
    font-size: 10px;
    margin-top: 4px;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 6px var(--space-5);
    margin: var(--space-3) 0;
    font-size: var(--size-1);
  }
  dt {
    color: var(--ink-3);
  }
  dd {
    margin: 0;
  }
  .small {
    font-size: var(--size-1);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    align-items: flex-start;
  }
</style>
