<script lang="ts">
  import { addNote, deleteNote, listNotes, updateNote } from "$lib/api";
  import { t } from "$lib/i18n/index.svelte";

  import { run } from "$lib/stores/toast.svelte";
  import type { Note } from "$lib/types";

  interface Props {
    itemId: string;
    refreshKey?: number;
    /** Hidden when a parent Section already shows the title. */
    heading?: boolean;
  }
  let { itemId, refreshKey = 0, heading = true }: Props = $props();

  let notes = $state<Note[]>([]);
  let draft = $state("");
  let editingId = $state<string | null>(null);
  let editText = $state("");

  export async function reload(): Promise<void> {
    const n = await run(listNotes(itemId));
    if (n) notes = n;
  }

  $effect(() => {
    void itemId;
    void refreshKey;
    void reload();
  });

  async function save() {
    const body = draft.trim();
    if (!body) return;
    const n = await run(addNote(itemId, body, "user"));
    if (n) {
      draft = "";
      await reload();
    }
  }

  function startEdit(n: Note) {
    editingId = n.id;
    editText = n.body;
  }

  async function commitEdit() {
    if (!editingId) return;
    const id = editingId;
    editingId = null;
    if (editText.trim()) await run(updateNote(id, editText.trim()));
    await reload();
  }

  async function remove(id: string) {
    await run(deleteNote(id));
    await reload();
  }

  function onkey(e: KeyboardEvent, action: () => void) {
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      action();
    }
    if (e.key === "Escape") {
      editingId = null;
      (e.currentTarget as HTMLElement).blur();
    }
  }
</script>

<section class="notes">
  {#if heading}<div class="label">{t("notes.label")}</div>{/if}
  {#if notes.length === 0}
    <p class="muted hint">{t("notes.hint")}</p>
  {/if}
  <ul>
    {#each notes as n (n.id)}
      <li>
        {#if editingId === n.id}
          <textarea
            class="textarea"
            dir="auto"
            bind:value={editText}
            onkeydown={(e) => onkey(e, commitEdit)}
            onblur={commitEdit}
          ></textarea>
        {:else}
          <button class="note prose" dir="auto" onclick={() => startEdit(n)}>{n.body}</button>
        {/if}
        <div class="meta">
          {#if n.source === "chat"}<span class="label tag">{t("notes.fromChat")}</span>{/if}
          <button class="link" onclick={() => remove(n.id)}>{t("tree.delete")}</button>
        </div>
      </li>
    {/each}
  </ul>
  <div class="add">
    <textarea
      class="textarea"
      placeholder={t("notes.placeholder")}
      dir="auto"
      bind:value={draft}
      onkeydown={(e) => onkey(e, save)}
    ></textarea>
    <div class="row">
      <span class="label">{t("notes.shortcut")}</span>
      <button class="btn" onclick={save} disabled={!draft.trim()}>{t("notes.add")}</button>
    </div>
  </div>
</section>

<style>
  .notes {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .hint {
    font-size: var(--size-1);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  li {
    border-inline-start: 2px solid var(--line-soft);
    padding-inline-start: var(--space-3);
  }
  .note {
    display: block;
    width: 100%;
    text-align: start;
    background: none;
    border: 0;
    padding: 2px 0;
    cursor: text;
    white-space: pre-wrap;
    font-size: var(--size-1);
  }
  .meta {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    margin-top: 2px;
  }
  .tag {
    font-size: 10px;
  }
  .add {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
</style>
