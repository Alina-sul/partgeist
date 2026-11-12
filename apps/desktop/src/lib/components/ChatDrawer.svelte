<script lang="ts">
  import { addNote, clearChat, listChat, sendChat } from "$lib/api";
  import { usd } from "$lib/format";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { stream } from "$lib/stores/stream.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import type { ChatMessage } from "$lib/types";
  import Markdown from "./Markdown.svelte";

  interface Props {
    itemId: string;
    title: string;
    onclose: () => void;
    onnoteadded: () => void;
  }
  let { itemId, title, onclose, onnoteadded }: Props = $props();

  let messages = $state<ChatMessage[]>([]);
  let text = $state("");
  let list = $state<HTMLElement | null>(null);
  let input = $state<HTMLTextAreaElement | null>(null);
  let confirmClear = $state(false);

  const running = $derived(jobs.active.find((j) => j.kind === "chat" && j.itemId === itemId));
  const pending = $derived(running !== undefined);
  const partial = $derived(running ? stream.get(running.id) : "");
  const lastDone = $derived(
    jobs.all.find((j) => j.kind === "chat" && j.itemId === itemId && j.status === "done")
      ?.updatedAt,
  );
  const failed = $derived(
    jobs.all.find((j) => j.kind === "chat" && j.itemId === itemId)?.status === "failed",
  );

  async function reload() {
    const m = await run(listChat(itemId));
    if (m) messages = m;
    requestAnimationFrame(() => list?.scrollTo({ top: list.scrollHeight }));
  }

  $effect(() => {
    void lastDone;
    void reload();
  });

  $effect(() => {
    void partial;
    list?.scrollTo({ top: list.scrollHeight });
  });

  $effect(() => input?.focus());

  async function send() {
    const t = text.trim();
    if (!t || pending) return;
    text = "";
    const j = await run(sendChat(itemId, t));
    if (j) {
      jobs.put(j);
      await reload();
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      void send();
    }
  }

  async function keep(m: ChatMessage) {
    const n = await run(addNote(itemId, m.body, "chat"));
    if (n) {
      toast.show("Kept as a note");
      onnoteadded();
    }
  }

  async function clear() {
    confirmClear = false;
    await run(clearChat(itemId));
    await reload();
  }
</script>

<aside class="drawer">
  <header>
    <div>
      <div class="label">Chat about</div>
      <h3>{title}</h3>
    </div>
    <button class="btn btn-quiet" onclick={onclose}>Close · esc</button>
  </header>

  <div class="messages" bind:this={list}>
    {#if messages.length === 0}
      <p class="muted intro">
        Ask anything: what the pins do, how to test it, what to build with it. Good answers can be
        kept as notes.
      </p>
    {/if}
    {#each messages as m (m.id)}
      <div class="msg {m.role}">
        {#if m.role === "assistant"}
          <Markdown source={m.body} />
          <div class="meta">
            <button class="link" onclick={() => keep(m)}>keep as note</button>
            {#if m.costUsd !== null}<span class="label cost">{usd(m.costUsd)}</span>{/if}
          </div>
        {:else}
          <p class="prose">{m.body}</p>
        {/if}
      </div>
    {/each}
    {#if pending && partial}
      <div class="msg assistant streaming">
        <Markdown source={partial} />
        <span class="cursor pulse"></span>
      </div>
    {:else if pending}
      <div class="msg assistant"><span class="dots mono pulse">· · ·</span></div>
    {:else if failed && messages.at(-1)?.role === "user"}
      <p class="muted mono small">Claude did not answer. Check Activity for the error.</p>
    {/if}
  </div>

  <footer>
    <textarea
      class="textarea"
      rows="2"
      placeholder="Ask about this part…"
      bind:value={text}
      bind:this={input}
      {onkeydown}
    ></textarea>
    <div class="row">
      {#if confirmClear}
        <span class="mono small">Forget this conversation?</span>
        <button class="btn btn-danger" onclick={clear}>Clear</button>
        <button class="btn btn-quiet" onclick={() => (confirmClear = false)}>Cancel</button>
      {:else}
        <button class="link" onclick={() => (confirmClear = true)} disabled={messages.length === 0}>
          clear conversation
        </button>
        <span class="label">Enter to send · Shift+Enter newline</span>
      {/if}
      <button class="btn btn-primary" onclick={send} disabled={!text.trim() || pending}>Send</button
      >
    </div>
  </footer>
</aside>

<style>
  .drawer {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    width: min(520px, 48vw);
    background: var(--paper);
    border-left: var(--border);
    display: flex;
    flex-direction: column;
    z-index: 40;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    padding: var(--space-5) var(--space-5) var(--space-3);
    border-bottom: var(--border-soft);
  }
  .messages {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-4) var(--space-5);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .intro {
    font-size: var(--size-1);
  }
  .msg {
    max-width: 92%;
    font-size: var(--size-1);
  }
  .msg.user {
    align-self: flex-end;
    background: var(--paper-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius);
    white-space: pre-wrap;
  }
  .msg.assistant {
    align-self: flex-start;
  }
  .meta {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    margin-top: var(--space-2);
  }
  .cost {
    font-size: 10px;
  }
  .dots {
    letter-spacing: 0.2em;
    color: var(--ink-3);
  }
  .cursor {
    display: inline-block;
    width: 7px;
    height: 1em;
    vertical-align: text-bottom;
    background: var(--ink-3);
    margin-left: 2px;
  }
  footer {
    padding: var(--space-3) var(--space-5) var(--space-5);
    border-top: var(--border-soft);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .row .label {
    flex: 1;
    text-align: right;
    font-size: 10px;
  }
  .small {
    font-size: var(--size-0);
  }
</style>
