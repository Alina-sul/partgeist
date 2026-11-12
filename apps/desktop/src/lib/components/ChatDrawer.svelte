<script lang="ts">
  import { addNote, cancelJob, clearChat, listChat, retryJob, sendChat } from "$lib/api";
  import { untrack } from "svelte";
  import { usd } from "$lib/format";
  import { t } from "$lib/i18n/index.svelte";

  import { jobs } from "$lib/stores/jobs.svelte";
  import { run, toast } from "$lib/stores/toast.svelte";
  import type { ChatMessage } from "$lib/types";
  import Markdown from "./Markdown.svelte";

  interface Props {
    itemId: string;
    title: string;
    /** A question to send as soon as the drawer opens (hover-to-ask on a term). */
    seed?: string | null;
    onclose: () => void;
    onnoteadded: () => void;
  }
  let { itemId, title, seed = null, onclose, onnoteadded }: Props = $props();

  let messages = $state<ChatMessage[]>([]);
  let text = $state("");
  let list = $state<HTMLElement | null>(null);
  let input = $state<HTMLTextAreaElement | null>(null);
  let confirmClear = $state(false);

  const running = $derived(jobs.active.find((j) => j.kind === "chat" && j.itemId === itemId));
  const pending = $derived(running !== undefined);
  const lastDone = $derived(
    jobs.all.find((j) => j.kind === "chat" && j.itemId === itemId && j.status === "done")
      ?.updatedAt,
  );
  const failedJob = $derived.by(() => {
    const last = jobs.all.find((j) => j.kind === "chat" && j.itemId === itemId);
    return last?.status === "failed" ? last : null;
  });

  // A finished answer is revealed word by word (the whole text is already here, so no partial
  // markdown ever flashes). Only answers that arrive while the drawer is open animate.
  let reveal = $state<{ id: string; tokens: string[]; n: number } | null>(null);
  let lastSeenId: string | null | undefined = undefined;
  let timer: ReturnType<typeof setInterval> | undefined;

  async function reload() {
    const m = await run(listChat(itemId));
    if (!m) return;
    const last = m.at(-1);
    if (lastSeenId !== undefined && last?.role === "assistant" && last.id !== lastSeenId) {
      startReveal(last);
    }
    lastSeenId = last?.id ?? null;
    messages = m;
    requestAnimationFrame(() => list?.scrollTo({ top: list.scrollHeight }));
  }

  function startReveal(m: ChatMessage) {
    clearInterval(timer);
    const tokens = m.body.split(/(\s+)/); // words and the whitespace between them
    reveal = { id: m.id, tokens, n: 0 };
    const stepMs = Math.max(12, Math.min(45, 2500 / tokens.length));
    timer = setInterval(() => {
      if (!reveal) return clearInterval(timer);
      reveal.n = Math.min(reveal.tokens.length, reveal.n + 2);
      list?.scrollTo({ top: list.scrollHeight });
      if (reveal.n >= reveal.tokens.length) {
        clearInterval(timer);
        reveal = null;
      }
    }, stepMs);
  }

  $effect(() => () => clearInterval(timer));

  function shownBody(m: ChatMessage): string {
    return reveal?.id === m.id ? reveal.tokens.slice(0, reveal.n).join("") : m.body;
  }

  $effect(() => {
    void lastDone;
    void reload();
  });

  $effect(() => input?.focus());

  // Send the seeded question once per value; untracked so job state changes cannot resend it.
  let sentSeed: string | null = null;
  $effect(() => {
    const s = seed;
    if (!s || s === sentSeed) return;
    sentSeed = s;
    untrack(() => void send(s));
  });

  async function stop() {
    if (!running) return;
    const j = await run(cancelJob(running.id));
    if (j) jobs.put(j);
  }

  async function retryLast() {
    const j = failedJob ? await run(retryJob(failedJob.id)) : undefined;
    if (j) jobs.put(j);
  }

  async function send(body = text.trim()) {
    if (!body || pending) return;
    text = "";
    const j = await run(sendChat(itemId, body));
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
      toast.show(t("chat.kept"));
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
      <div class="label">{t("chat.about")}</div>
      <h3 dir="auto">{title}</h3>
    </div>
    <button class="btn btn-quiet" onclick={onclose}>{t("common.closeEsc")}</button>
  </header>

  <div class="messages" bind:this={list}>
    {#if messages.length === 0}
      <p class="muted intro">{t("chat.intro")}</p>
    {/if}
    {#each messages as m (m.id)}
      <div class="msg {m.role}">
        {#if m.role === "assistant"}
          <Markdown source={shownBody(m)} />
          <div class="meta">
            <button class="link" onclick={() => keep(m)}>{t("chat.keep")}</button>
            {#if m.costUsd !== null}<span class="label cost">{usd(m.costUsd)}</span>{/if}
          </div>
        {:else}
          <p class="prose" dir="auto">{m.body}</p>
        {/if}
      </div>
    {/each}
    {#if pending}
      <div class="msg assistant"><span class="dots mono pulse">· · ·</span></div>
    {:else if failedJob && messages.at(-1)?.role === "user"}
      <p class="muted mono small">
        {failedJob.error === "cancelled" ? t("chat.stopped") : t("chat.noAnswer")}
        <button class="link" onclick={retryLast}>{t("common.tryAgain")}</button>
      </p>
    {/if}
  </div>

  <footer>
    <textarea
      class="textarea"
      rows="2"
      placeholder={t("chat.placeholder")}
      dir="auto"
      bind:value={text}
      bind:this={input}
      {onkeydown}
    ></textarea>
    <div class="row">
      {#if confirmClear}
        <span class="mono small">{t("chat.forgetQ")}</span>
        <button class="btn btn-danger" onclick={clear}>{t("chat.clear")}</button>
        <button class="btn btn-quiet" onclick={() => (confirmClear = false)}
          >{t("common.cancel")}</button
        >
      {:else}
        <button class="link" onclick={() => (confirmClear = true)} disabled={messages.length === 0}>
          {t("chat.clearConv")}
        </button>
        <span class="label">{t("chat.hint")}</span>
      {/if}
      {#if pending}
        <button class="btn" onclick={stop}>{t("chat.stop")}</button>
      {:else}
        <button class="btn btn-primary" onclick={() => send()} disabled={!text.trim()}
          >{t("chat.send")}</button
        >
      {/if}
    </div>
  </footer>
</aside>

<style>
  .drawer {
    position: fixed;
    top: 0;
    inset-inline-end: 0;
    bottom: 0;
    width: min(520px, 48vw);
    background: var(--paper);
    border-inline-start: var(--border);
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
    text-align: end;
    font-size: 10px;
  }
  .small {
    font-size: var(--size-0);
  }
</style>
