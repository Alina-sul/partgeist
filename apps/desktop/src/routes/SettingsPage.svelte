<script lang="ts">
  import { save as saveDialog } from "@tauri-apps/plugin-dialog";
  import { openPath } from "@tauri-apps/plugin-opener";
  import { exportCatalogue, getSettings, saveSettings, usageTotals } from "$lib/api";
  import { usd } from "$lib/format";
  import { paths } from "$lib/stores/paths.svelte";
  import { theme, type ThemeMode } from "$lib/stores/theme.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { ExportFormat, Settings, UsageTotals } from "$lib/types";

  let settings = $state<Settings | null>(null);
  let usage = $state<UsageTotals | null>(null);

  const models = [
    ["", "Claude Code default"],
    ["sonnet", "Sonnet"],
    ["opus", "Opus"],
    ["haiku", "Haiku"],
  ] as const;

  $effect(() => {
    ui.setCrumbs([{ id: "#/settings", name: "Settings" }]);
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
    if (r !== undefined) toast.show(`Exported to ${path}`);
  }

  async function save(e: Event) {
    e.preventDefault();
    if (!settings) return;
    const s = await run(saveSettings(settings));
    if (s) {
      settings = s;
      await theme.set(s.theme as ThemeMode);
      toast.show("Settings saved");
    }
  }
</script>

<div class="page settings">
  <div class="page-head"><h1>Settings</h1></div>

  {#if settings}
    <form class="form" onsubmit={save}>
      <div class="label">Claude</div>
      <div class="two">
        <label class="field">
          <span class="label">Model for identification</span>
          <select class="select mono" bind:value={settings.modelAnalyze}>
            {#each models as [v, l] (v)}<option value={v}>{l}</option>{/each}
          </select>
          <span class="label hint">sonnet ≈ $0.02 per photo · opus/fable ≈ $0.15</span>
        </label>
        <label class="field">
          <span class="label">Model for chat and deep dives</span>
          <select class="select mono" bind:value={settings.modelChat}>
            {#each models as [v, l] (v)}<option value={v}>{l}</option>{/each}
          </select>
        </label>
      </div>
      <label class="check mono">
        <input type="checkbox" bind:checked={settings.chatWebTools} />
        Allow web lookups in chat (datasheets; costs more tokens)
      </label>
      <label class="field">
        <span class="label"
          >Path to the claude binary <span class="muted">(empty = find on PATH)</span></span
        >
        <input
          class="input mono"
          bind:value={settings.claudeBin}
          placeholder="/usr/local/bin/claude"
        />
      </label>

      <div class="label top">Appearance</div>
      <label class="field">
        <span class="label">Theme</span>
        <select class="select mono" bind:value={settings.theme}>
          <option value="system">Follow system</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
      </label>

      <div><button class="btn btn-primary" type="submit">Save settings</button></div>
    </form>
  {/if}

  <hr class="hr" />

  <section class="usage">
    <div class="label">Usage</div>
    {#if usage}
      <dl class="mono">
        <dt>Claude calls</dt>
        <dd>{usage.jobs}</dd>
        <dt>Cost</dt>
        <dd>{usd(usage.costUsd)}</dd>
        <dt>Input tokens</dt>
        <dd>{usage.inputTokens.toLocaleString()}</dd>
        <dt>Output tokens</dt>
        <dd>{usage.outputTokens.toLocaleString()}</dd>
      </dl>
    {/if}
    <p class="muted small">
      Token-saving by design: one structured call per identification with a downscaled photo; chats
      carry only a ~200-token item card and run with no tools; deep dives are generated once and
      cached.
    </p>
  </section>

  <hr class="hr" />

  <section>
    <div class="label">Export</div>
    <div class="row">
      <button class="btn" onclick={() => exportAs("json")}>Export JSON…</button>
      <button class="btn" onclick={() => exportAs("csv")}>Export CSV…</button>
    </div>
    <p class="muted small">
      JSON includes notes and builds and is the backup format; CSV is a flat item list. Photos and
      sketches stay in the data folder below.
    </p>
  </section>

  <hr class="hr" />

  <section>
    <div class="label">Data</div>
    <p class="mono small">{paths.dir ?? "…"}</p>
    <button class="btn" onclick={() => paths.dir && run(openPath(paths.dir))}>Open folder</button>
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
