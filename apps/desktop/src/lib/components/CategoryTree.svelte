<script lang="ts">
  import { createCategory, deleteCategory, renameCategory } from "$lib/api";
  import { categoryLabel } from "$lib/i18n/categories";
  import { t } from "$lib/i18n/index.svelte";
  import { href, router } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { run } from "$lib/stores/toast.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Category } from "$lib/types";

  type Edit = { id: string | null; mode: "rename" | "child" | "delete" };

  const STORAGE = "partgeist.tree";
  function loadCollapsed(): Record<string, boolean> {
    try {
      const raw = localStorage.getItem(STORAGE);
      return raw ? (JSON.parse(raw) as Record<string, boolean>) : {};
    } catch {
      return {};
    }
  }
  let collapsed = $state<Record<string, boolean>>(loadCollapsed());
  $effect(() => {
    const snapshot = JSON.stringify(collapsed);
    try {
      localStorage.setItem(STORAGE, snapshot);
    } catch {
      // Storage blocked: state still works for this session.
    }
  });

  // The ancestor of whatever page is open (category or item) is always visible.
  $effect(() => {
    const parents = ui.crumbs
      .map((c) => categories.byId(c.id)?.parentId)
      .filter((p): p is string => typeof p === "string");
    if (parents.some((p) => collapsed[p])) {
      const next = { ...collapsed };
      for (const p of parents) next[p] = false;
      collapsed = next;
    }
  });

  function setAll(open: boolean) {
    const next: Record<string, boolean> = {};
    for (const r of categories.roots) next[r.id] = !open;
    collapsed = next;
  }
  let menuFor = $state<string | null>(null);
  let edit = $state<Edit | null>(null);
  let draft = $state("");
  const activeId = $derived(router.current.name === "category" ? router.current.params.id : null);

  function toggle(id: string) {
    collapsed = { ...collapsed, [id]: !collapsed[id] };
  }

  function openMenu(id: string, e: MouseEvent) {
    e.stopPropagation();
    menuFor = menuFor === id ? null : id;
  }

  function begin(mode: Edit["mode"], c: Category | null) {
    menuFor = null;
    edit = { id: c?.id ?? null, mode };
    draft = mode === "rename" && c ? c.name : "";
    if (c && mode === "child") collapsed = { ...collapsed, [c.id]: false };
  }

  function cancel() {
    edit = null;
    draft = "";
  }

  async function commit() {
    if (!edit) return;
    const name = draft.trim();
    if (edit.mode === "delete") {
      await run(deleteCategory(edit.id ?? ""));
    } else if (!name) {
      return cancel();
    } else if (edit.mode === "rename") {
      await run(renameCategory(edit.id ?? "", name));
    } else {
      await run(createCategory(edit.id, name));
    }
    cancel();
    await categories.refresh();
  }

  function onkey(e: KeyboardEvent) {
    if (e.key === "Enter") void commit();
    if (e.key === "Escape") cancel();
  }

  const deletable = (c: Category) =>
    Number(c.itemCount) === 0 && categories.children(c.id).length === 0;

  $effect(() => {
    if (!menuFor) return;
    const close = (e: Event) => {
      if (e instanceof KeyboardEvent && e.key !== "Escape") return;
      menuFor = null;
    };
    window.addEventListener("click", close);
    window.addEventListener("keydown", close);
    return () => {
      window.removeEventListener("click", close);
      window.removeEventListener("keydown", close);
    };
  });

  const focus = (el: HTMLInputElement) => el.focus();
</script>

{#snippet editor(placeholder: string, indent: boolean)}
  <div class="row editor" class:child={indent}>
    <input
      class="inline mono"
      {placeholder}
      bind:value={draft}
      onkeydown={onkey}
      onblur={cancel}
      use:focus
    />
  </div>
{/snippet}

{#snippet menu(c: Category)}
  {#if menuFor === c.id}
    <div class="menu" role="menu">
      <button role="menuitem" onclick={() => begin("rename", c)}>{t("tree.rename")}</button>
      <button role="menuitem" onclick={() => begin("child", c)}>{t("tree.newSub")}</button>
      <button role="menuitem" disabled={!deletable(c)} onclick={() => begin("delete", c)}>
        {t("tree.delete")}
      </button>
    </div>
  {/if}
{/snippet}

{#snippet rowBody(c: Category, isRoot: boolean)}
  {#if edit?.id === c.id && edit.mode === "rename"}
    <input
      class="inline mono name"
      bind:value={draft}
      onkeydown={onkey}
      onblur={cancel}
      use:focus
    />
  {:else if edit?.id === c.id && edit.mode === "delete"}
    <span class="name mono confirm">{t("tree.deleteQ")}</span>
    <button class="tiny danger" onclick={commit}>{t("common.yes")}</button>
    <button class="tiny" onclick={cancel}>{t("common.no")}</button>
  {:else}
    <a class="name" href={href(`/c/${c.id}`)}>{categoryLabel(c.name)}</a>
    <span class="mono n">
      {(isRoot ? categories.subtreeCount(c.id) : Number(c.itemCount)) || ""}
    </span>
    <button class="more mono" onclick={(e) => openMenu(c.id, e)} aria-label={t("tree.actions")}>
      ⋯
    </button>
    {@render menu(c)}
  {/if}
{/snippet}

<nav class="tree">
  {#if categories.roots.length > 1}
    <div class="tools mono">
      <button class="link" onclick={() => setAll(false)}>{t("tree.collapseAll")}</button>
      <button class="link" onclick={() => setAll(true)}>{t("tree.expandAll")}</button>
    </div>
  {/if}
  <a
    class="row root"
    class:active={router.current.name === "home" && !router.current.query.get("q")}
    href={href("/")}
  >
    <span class="name">{t("tree.all")}</span>
  </a>
  {#if categories.list.length === 0}
    <p class="empty muted">{t("tree.empty")}</p>
  {/if}
  {#each categories.roots as root (root.id)}
    {@const kids = categories.children(root.id)}
    <div class="row root" class:active={activeId === root.id} class:open={menuFor === root.id}>
      {#if kids.length}
        <button
          class="caret"
          class:open={!collapsed[root.id]}
          onclick={() => toggle(root.id)}
          aria-label={t("tree.toggle")}
        ></button>
      {:else}
        <span class="caret-space"></span>
      {/if}
      {@render rowBody(root, true)}
    </div>
    {#if edit?.id === root.id && edit.mode === "child"}
      {@render editor(t("tree.newSubPlaceholder"), true)}
    {/if}
    {#if kids.length && !collapsed[root.id]}
      {#each kids as kid (kid.id)}
        <div class="row child" class:active={activeId === kid.id} class:open={menuFor === kid.id}>
          {@render rowBody(kid, false)}
        </div>
        {#if edit?.id === kid.id && edit.mode === "child"}
          {@render editor(t("tree.newSubPlaceholder"), true)}
        {/if}
      {/each}
    {/if}
  {/each}
  {#if edit?.id === null && edit.mode === "child"}
    {@render editor(t("tree.newCategoryPlaceholder"), false)}
  {:else}
    <button class="row root add" onclick={() => begin("child", null)}
      >{t("tree.addCategory")}</button
    >
  {/if}
</nav>

<style>
  .tree {
    display: flex;
    flex-direction: column;
  }
  .tools {
    display: flex;
    gap: var(--space-3);
    padding: 0 6px var(--space-2);
    font-size: 10px;
  }
  .tools .link {
    font-size: 10px;
  }
  .empty {
    font-size: var(--size-0);
    padding: var(--space-2) 6px;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px 4px 4px;
    border-inline-start: 2px solid transparent;
    border-radius: var(--radius);
    text-decoration: none;
    font-size: var(--size-1);
    color: var(--ink-2);
    min-height: 26px;
  }
  .row:hover,
  .row.active {
    color: var(--ink);
  }
  .row.active {
    background: var(--paper);
    border-inline-start-color: var(--accent);
  }
  .root {
    margin-top: 2px;
  }
  .child {
    padding-inline-start: 24px;
  }
  .name {
    flex: 1;
    text-decoration: none;
    color: inherit;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .n {
    color: var(--ink-3);
    font-size: 11px;
  }
  .caret,
  .caret-space {
    width: 14px;
    height: 14px;
    flex-shrink: 0;
  }
  .caret {
    border: 0;
    background: none;
    padding: 0;
    cursor: pointer;
    position: relative;
  }
  .caret::before {
    content: "";
    position: absolute;
    inset-inline-start: 4px;
    top: 3px;
    width: 5px;
    height: 5px;
    border-right: 1.5px solid var(--ink-3);
    border-bottom: 1.5px solid var(--ink-3);
    transform: rotate(-45deg);
    transition: transform var(--dur);
  }
  :global(:root[dir="rtl"]) .caret::before {
    transform: rotate(135deg);
  }
  .caret.open::before,
  :global(:root[dir="rtl"]) .caret.open::before {
    transform: rotate(45deg);
    top: 1px;
  }
  .more {
    border: 0;
    background: none;
    padding: 0 2px;
    cursor: pointer;
    color: var(--ink-3);
    font-size: 13px;
    line-height: 1;
    opacity: 0;
  }
  .row:hover .more,
  .row.open .more,
  .more:focus-visible {
    opacity: 1;
  }
  .menu {
    position: absolute;
    inset-inline-end: 4px;
    top: 100%;
    z-index: 20;
    display: flex;
    flex-direction: column;
    background: var(--paper);
    border: var(--border);
    border-radius: var(--radius);
    min-width: 150px;
  }
  .menu button {
    border: 0;
    background: none;
    text-align: start;
    padding: 6px 10px;
    font-family: var(--font-mono);
    font-size: var(--size-0);
    cursor: pointer;
    color: var(--ink);
  }
  .menu button:hover:not(:disabled) {
    background: var(--paper-2);
  }
  .menu button:disabled {
    color: var(--ink-3);
    cursor: default;
  }
  .inline {
    flex: 1;
    min-width: 0;
    background: var(--paper);
    border: 0;
    border-bottom: 1px solid var(--accent);
    padding: 2px 0;
    font-size: var(--size-0);
  }
  .inline:focus {
    outline: none;
  }
  .confirm {
    color: var(--accent);
    font-size: var(--size-0);
  }
  .tiny {
    border: var(--border-soft);
    background: none;
    border-radius: var(--radius);
    padding: 0 6px;
    font-family: var(--font-mono);
    font-size: 10px;
    cursor: pointer;
    color: var(--ink-2);
  }
  .tiny.danger {
    border-color: var(--accent);
    color: var(--accent);
  }
  .add {
    border: 0;
    background: none;
    cursor: pointer;
    font-family: var(--font-mono);
    font-size: var(--size-0);
    color: var(--ink-3);
    text-align: start;
    margin-top: var(--space-2);
  }
  .add:hover {
    color: var(--ink);
  }
</style>
