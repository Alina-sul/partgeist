<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { navigate, router } from "$lib/router.svelte";

  interface Props {
    large?: boolean;
    placeholder?: string;
    /** Cmd+Enter: hand the query to Claude instead of the keyword index. */
    onask?: (query: string) => void;
  }
  let { large = false, placeholder, onask }: Props = $props();

  let value = $state(router.current.query.get("q") ?? "");
  let timer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    // Keep the field in sync when the route changes from elsewhere (e.g. breadcrumbs).
    const q = router.current.query.get("q") ?? "";
    if (router.current.name !== "home") value = "";
    else if (q !== value) value = q;
  });

  function go() {
    const q = value.trim();
    navigate(q ? `/?q=${encodeURIComponent(q)}` : "/");
  }

  function oninput() {
    clearTimeout(timer);
    timer = setTimeout(go, 180);
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && e.metaKey && onask && value.trim()) {
      e.preventDefault();
      clearTimeout(timer);
      go();
      onask(value.trim());
      return;
    }
    if (e.key === "Enter") {
      clearTimeout(timer);
      go();
    }
    if (e.key === "Escape") (e.currentTarget as HTMLInputElement).blur();
  }
</script>

<input
  id="search"
  class="search"
  class:large
  type="search"
  spellcheck="false"
  autocomplete="off"
  placeholder={placeholder ?? t("search.placeholder")}
  bind:value
  {oninput}
  {onkeydown}
/>

<style>
  .search {
    width: 100%;
    background: var(--paper);
    border: 0;
    border-bottom: var(--border);
    padding: 6px 2px;
    font-size: var(--size-1);
    font-family: var(--font-mono);
    user-select: text;
    -webkit-user-select: text;
  }
  .search:focus {
    outline: none;
    border-bottom-color: var(--accent);
  }
  .search::-webkit-search-cancel-button {
    -webkit-appearance: none;
  }
  .large {
    font-family: var(--font-title);
    font-size: var(--size-4);
    padding: var(--space-3) 0;
    letter-spacing: -0.01em;
  }
  .large::placeholder {
    color: var(--ink-3);
    font-style: italic;
  }
</style>
