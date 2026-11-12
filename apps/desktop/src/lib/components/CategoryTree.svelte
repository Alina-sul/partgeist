<script lang="ts">
  import { href, router } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";

  let collapsed = $state<Record<string, boolean>>({});
  const activeId = $derived(router.current.name === "category" ? router.current.params.id : null);

  function toggle(id: string) {
    collapsed = { ...collapsed, [id]: !collapsed[id] };
  }
</script>

<nav class="tree">
  <a
    class="row root"
    class:active={router.current.name === "home" && !router.current.query.get("q")}
    href={href("/")}
  >
    <span class="name">All items</span>
  </a>
  {#each categories.roots as root (root.id)}
    {@const kids = categories.children(root.id)}
    <div class="row root" class:active={activeId === root.id}>
      {#if kids.length}
        <button
          class="caret"
          class:open={!collapsed[root.id]}
          onclick={() => toggle(root.id)}
          aria-label="toggle"
        ></button>
      {:else}
        <span class="caret-space"></span>
      {/if}
      <a class="name" href={href(`/c/${root.id}`)}>{root.name}</a>
      <span class="mono n">{categories.subtreeCount(root.id) || ""}</span>
    </div>
    {#if kids.length && !collapsed[root.id]}
      {#each kids as kid (kid.id)}
        <a class="row child" class:active={activeId === kid.id} href={href(`/c/${kid.id}`)}>
          <span class="name">{kid.name}</span>
          <span class="mono n">{Number(kid.itemCount) || ""}</span>
        </a>
      {/each}
    {/if}
  {/each}
</nav>

<style>
  .tree {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px 4px 6px;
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
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .root {
    margin-top: 2px;
  }
  .root .name {
    font-weight: 500;
  }
  .child {
    padding-left: 26px;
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
    left: 4px;
    top: 3px;
    width: 5px;
    height: 5px;
    border-right: 1.5px solid var(--ink-3);
    border-bottom: 1.5px solid var(--ink-3);
    transform: rotate(-45deg);
    transition: transform var(--dur);
  }
  .caret.open::before {
    transform: rotate(45deg);
    top: 1px;
  }
</style>
