<script lang="ts">
  import { createBuild, listBuilds, setBuildItem } from "$lib/api";
  import { t } from "$lib/i18n/index.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import type { Build } from "$lib/types";

  let { itemId, onadded }: { itemId: string; onadded: () => void } = $props();

  let open = $state(false);
  let builds = $state<Build[]>([]);
  let choice = $state("");
  let newName = $state("");

  async function show() {
    open = true;
    const b = await run(listBuilds());
    if (b) builds = b;
  }

  async function add() {
    let id = choice;
    if (choice === "__new") {
      if (!newName.trim()) return;
      const b = await run(createBuild(newName.trim()));
      if (!b) return;
      id = b.id;
    }
    if (!id) return;
    await run(setBuildItem(id, itemId, 1));
    open = false;
    choice = "";
    newName = "";
    onadded();
  }
</script>

{#if !open}
  <button class="link" onclick={show}>{t("picker.addToBuild")}</button>
{:else}
  <div class="picker">
    <select class="select mono" bind:value={choice}>
      <option value="">{t("picker.choose")}</option>
      {#each builds as b (b.id)}<option value={b.id}>{b.name}</option>{/each}
      <option value="__new">{t("picker.new")}</option>
    </select>
    {#if choice === "__new"}
      <input class="input" placeholder={t("picker.name")} bind:value={newName} />
    {/if}
    <div class="row">
      <button class="btn" onclick={add} disabled={!choice}>{t("common.add")}</button>
      <button class="btn btn-quiet" onclick={() => (open = false)}>{t("common.cancel")}</button>
    </div>
  </div>
{/if}

<style>
  .picker {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-width: 320px;
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
</style>
