<script lang="ts">
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { href, router } from "$lib/router.svelte";
  import { theme } from "$lib/stores/theme.svelte";
  import CategoryTree from "./CategoryTree.svelte";

  const name = $derived(router.current.name);

  // Drag the inner edge to resize; the width is remembered per machine.
  const KEY = "partgeist.sidebar.width";
  const MIN = 180;
  const MAX = 520;
  const DEFAULT = 248;
  function stored(): number {
    try {
      const n = Number(localStorage.getItem(KEY));
      return n >= MIN && n <= MAX ? n : DEFAULT;
    } catch {
      return DEFAULT;
    }
  }
  let width = $state(stored());
  let dragging = $state(false);
  // One source of truth: toasts and anything else offset by the sidebar read the same token.
  $effect(() => document.documentElement.style.setProperty("--sidebar-w", `${width}px`));

  function startResize(e: PointerEvent) {
    const startX = e.clientX;
    const startW = width;
    const sign = i18n.dir === "rtl" ? -1 : 1;
    dragging = true;
    const move = (ev: PointerEvent) => {
      width = Math.min(MAX, Math.max(MIN, startW + sign * (ev.clientX - startX)));
    };
    const stop = () => {
      dragging = false;
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      try {
        localStorage.setItem(KEY, String(width));
      } catch {
        // Blocked storage: the width still holds for this session.
      }
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
  }
</script>

<aside class="sidebar">
  <div class="drag" data-tauri-drag-region></div>
  <div class="top">
    <a class="wordmark" href={href("/")}>Partgeist</a>
    <a class="btn btn-primary add" href={href("/add")}>{t("sidebar.addPart")}</a>
  </div>

  <div class="scroll">
    <CategoryTree />
  </div>

  <nav class="bottom">
    <a class="nav" class:active={name === "builds" || name === "build"} href={href("/builds")}
      >{t("sidebar.builds")}</a
    >
    <a class="nav" class:active={name === "settings"} href={href("/settings")}
      >{t("sidebar.settings")}</a
    >
    <div class="nav lang" role="group" aria-label={t("sidebar.language")}>
      <span>{t("sidebar.language")}</span>
      <span class="switch mono">
        <button class:on={i18n.lang === "en"} onclick={() => i18n.switchTo("en")}>EN</button>
        <span class="bar">|</span>
        <button class:on={i18n.lang === "he"} onclick={() => i18n.switchTo("he")}>עב</button>
      </span>
    </div>
    <button class="nav theme" onclick={() => theme.cycle()} title={t("sidebar.switchTheme")}>
      <span>{t("sidebar.theme")}</span>
      <span class="label">{t(`theme.${theme.mode}`)}</span>
    </button>
  </nav>
  <div
    class="resizer"
    class:dragging
    role="separator"
    aria-orientation="vertical"
    aria-label={t("sidebar.resize")}
    onpointerdown={startResize}
    ondblclick={() => (width = DEFAULT)}
  ></div>
</aside>

<style>
  .sidebar {
    position: relative;
    width: var(--sidebar-w);
    flex-shrink: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--paper-2);
    border-inline-end: var(--border-soft);
  }
  .resizer {
    position: absolute;
    top: 0;
    bottom: 0;
    inset-inline-end: -3px;
    width: 6px;
    cursor: col-resize;
    z-index: 5;
  }
  .resizer:hover,
  .resizer.dragging {
    background: var(--accent);
    opacity: 0.5;
  }
  .drag {
    height: 38px;
    flex-shrink: 0;
  }
  .top {
    padding: 0 var(--space-4) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  .wordmark {
    font-family: var(--font-title);
    font-size: var(--size-4);
    text-decoration: none;
    letter-spacing: -0.01em;
  }
  .add {
    text-align: center;
    text-decoration: none;
    padding: 8px 12px;
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 0 var(--space-2) var(--space-4);
  }
  .bottom {
    border-top: var(--border-soft);
    padding: var(--space-2);
    display: flex;
    flex-direction: column;
  }
  .nav {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2);
    padding: 6px 8px 6px 6px;
    text-decoration: none;
    color: var(--ink-2);
    font-size: var(--size-1);
    border-radius: var(--radius);
    background: none;
    border: 0;
    border-inline-start: 2px solid transparent;
    cursor: pointer;
    text-align: start;
    width: 100%;
  }
  .nav:hover,
  .nav.active {
    color: var(--ink);
  }
  .nav.active {
    border-inline-start-color: var(--accent);
  }
  .switch {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 10px;
  }
  .switch button {
    border: 0;
    background: none;
    padding: 0 2px;
    font: inherit;
    color: var(--ink-3);
    cursor: pointer;
  }
  .switch button.on {
    color: var(--accent);
  }
  .bar {
    color: var(--line-soft);
  }
  .theme .label {
    font-size: 10px;
  }
</style>
