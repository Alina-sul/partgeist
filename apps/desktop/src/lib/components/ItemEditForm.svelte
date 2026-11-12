<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";

  import type { Item, ItemDraft } from "$lib/types";
  import CategorySelect from "./CategorySelect.svelte";
  import ColorField from "./ColorField.svelte";

  interface Props {
    item: Item;
    onsave: (draft: ItemDraft) => void;
    oncancel: () => void;
  }
  let { item, onsave, oncancel }: Props = $props();

  // The form deliberately starts from a snapshot; edits must not be overwritten by refetches.
  const initial = untrack(() => item);
  let title = $state(initial.title);
  let partNumber = $state(initial.partNumber ?? "");
  let categoryId = $state(initial.categoryId);
  let description = $state(initial.description);
  let usedFor = $state(initial.usedFor ?? "");
  let count = $state(initial.count);
  let color = $state<string | null>(initial.color);

  function submit(e: Event) {
    e.preventDefault();
    onsave({
      title: title.trim(),
      partNumber: partNumber.trim() || null,
      categoryId,
      description: description.trim(),
      usedFor: usedFor.trim() || null,
      count: Math.max(0, Math.round(count)),
      color,
    });
  }
</script>

<form class="form" onsubmit={submit}>
  {#if initial.display}
    <p class="label hint">
      {t("item.editingSource", { lang: t(initial.language === "he" ? "lang.he" : "lang.en") })}
    </p>
  {/if}
  <label class="field"
    ><span class="label">{t("field.title")}</span><input
      class="input"
      dir="auto"
      bind:value={title}
      required
    /></label
  >
  <div class="two">
    <label class="field"
      ><span class="label">{t("field.partNumber")}</span><input
        class="input mono"
        bind:value={partNumber}
      /></label
    >
    <label class="field"
      ><span class="label">{t("field.count")}</span><input
        class="input mono"
        type="number"
        min="0"
        bind:value={count}
      /></label
    >
  </div>
  <label class="field"
    ><span class="label">{t("field.category")}</span><CategorySelect
      bind:value={categoryId}
    /></label
  >
  <label class="field"
    ><span class="label"
      >{t("field.whatItIs")} <span class="muted">{t("field.termHint")}</span></span
    ><textarea class="textarea" dir="auto" bind:value={description}></textarea></label
  >
  <label class="field">
    <span class="label"
      >{t("field.usedFor")} <span class="muted">{t("field.usedForHint")}</span></span
    >
    <textarea class="textarea" dir="auto" bind:value={usedFor}></textarea>
  </label>
  <ColorField bind:value={color} />
  <div class="row">
    <button class="btn btn-primary" type="submit">{t("form.saveChanges")}</button>
    <button class="btn btn-quiet" type="button" onclick={oncancel}>{t("common.cancelEsc")}</button>
  </div>
</form>

<style>
  .hint {
    font-size: 10px;
  }
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 120px;
    gap: var(--space-4);
  }
  .row {
    display: flex;
    gap: var(--space-2);
  }
</style>
