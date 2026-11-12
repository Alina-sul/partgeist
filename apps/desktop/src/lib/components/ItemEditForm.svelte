<script lang="ts">
  import { untrack } from "svelte";
  import type { Item, ItemDraft } from "$lib/types";
  import CategorySelect from "./CategorySelect.svelte";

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
  let identifiers = $state(initial.identifiers.join("\n"));
  let count = $state(initial.count);

  function submit(e: Event) {
    e.preventDefault();
    onsave({
      title: title.trim(),
      partNumber: partNumber.trim() || null,
      categoryId,
      description: description.trim(),
      usedFor: usedFor.trim() || null,
      identifiers: identifiers
        .split("\n")
        .map((s) => s.trim())
        .filter(Boolean),
      count: Math.max(0, Math.round(count)),
    });
  }
</script>

<form class="form" onsubmit={submit}>
  <label class="field"
    ><span class="label">Title</span><input class="input" bind:value={title} required /></label
  >
  <div class="two">
    <label class="field"
      ><span class="label">Part number</span><input
        class="input mono"
        bind:value={partNumber}
      /></label
    >
    <label class="field"
      ><span class="label">Count</span><input
        class="input mono"
        type="number"
        min="0"
        bind:value={count}
      /></label
    >
  </div>
  <label class="field"
    ><span class="label">Category</span><CategorySelect bind:value={categoryId} /></label
  >
  <label class="field"
    ><span class="label">What it is</span><textarea class="textarea" bind:value={description}
    ></textarea></label
  >
  <label class="field">
    <span class="label">Used for <span class="muted">(leave empty if self-explanatory)</span></span>
    <textarea class="textarea" bind:value={usedFor}></textarea>
  </label>
  <label class="field"
    ><span class="label">How to recognise it, one per line</span><textarea
      class="textarea mono"
      bind:value={identifiers}
    ></textarea></label
  >
  <div class="row">
    <button class="btn btn-primary" type="submit">Save changes</button>
    <button class="btn btn-quiet" type="button" onclick={oncancel}>Cancel · esc</button>
  </div>
</form>

<style>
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
