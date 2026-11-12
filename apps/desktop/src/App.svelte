<script lang="ts">
  import Sidebar from "$lib/components/Sidebar.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import TopBar from "$lib/components/TopBar.svelte";
  import { navigate, router } from "$lib/router.svelte";
  import { categories } from "$lib/stores/categories.svelte";
  import { jobs } from "$lib/stores/jobs.svelte";
  import { paths } from "$lib/stores/paths.svelte";
  import { theme } from "$lib/stores/theme.svelte";
  import Activity from "./routes/Activity.svelte";
  import Add from "./routes/Add.svelte";
  import BuildPage from "./routes/BuildPage.svelte";
  import Builds from "./routes/Builds.svelte";
  import Category from "./routes/Category.svelte";
  import Home from "./routes/Home.svelte";
  import ItemPage from "./routes/ItemPage.svelte";
  import SettingsPage from "./routes/SettingsPage.svelte";

  const pages = {
    home: Home,
    category: Category,
    item: ItemPage,
    add: Add,
    builds: Builds,
    build: BuildPage,
    settings: SettingsPage,
    activity: Activity,
    notfound: Home,
  } as const;

  const Page = $derived(pages[router.current.name]);

  $effect(() => {
    void theme.init();
    void paths.init();
    void categories.refresh();
    void jobs.init();
  });

  // Category counts change whenever an analysis is accepted elsewhere; cheap to refresh.
  $effect(() => {
    void jobs.all.length;
    void categories.refresh();
  });

  function onkeydown(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      const el = document.getElementById("search") as HTMLInputElement | null;
      if (el) el.focus();
      else {
        navigate("/");
        requestAnimationFrame(() =>
          (document.getElementById("search") as HTMLInputElement | null)?.focus(),
        );
      }
    }
  }
</script>

<svelte:window {onkeydown} />

<div class="shell">
  <Sidebar />
  <div class="content">
    <TopBar />
    <main>
      <Page />
    </main>
  </div>
</div>
<Toasts />

<style>
  .shell {
    display: flex;
    height: 100%;
  }
  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  main {
    flex: 1;
    overflow-y: auto;
  }
</style>
