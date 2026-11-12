<script lang="ts">
  import { addNote, deleteNote, listNotes, updateNote } from "$lib/api";
  import { run } from "$lib/stores/toast.svelte";
  import type { Note } from "$lib/types";

  let { itemId, refreshKey = 0 }: { itemId: string; refreshKey?: number } = $props();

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
  <div class="label">Notes</div>
  {#if notes.length === 0}
    <p class="muted hint">Things worth remembering: pin numbers, which drawer, what you learned.</p>
  {/if}
  <ul>
    {#each notes as n (n.id)}
      <li>
        {#if editingId === n.id}
          <textarea
            class="textarea"
            bind:value={editText}
            onkeydown={(e) => onkey(e, commitEdit)}
            onblur={commitEdit}
          ></textarea>
        {:else}
          <button class="note prose" onclick={() => startEdit(n)}>{n.body}</button>
        {/if}
        <div class="meta">
          {#if n.source === "chat"}<span class="label tag">from chat</span>{/if}
          <button class="link" onclick={() => remove(n.id)}>delete</button>
        </div>
      </li>
    {/each}
  </ul>
  <div class="add">
    <textarea
      class="textarea"
      placeholder="Add a note…"
      bind:value={draft}
      onkeydown={(e) => onkey(e, save)}
    ></textarea>
    <div class="row">
      <span class="label">⌘ + Enter to save</span>
      <button class="btn" onclick={save} disabled={!draft.trim()}>Add note</button>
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
    border-left: 2px solid var(--line-soft);
    padding-left: var(--space-3);
  }
  .note {
    display: block;
    width: 100%;
    text-align: left;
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
