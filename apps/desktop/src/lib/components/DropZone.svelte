<script lang="ts">
  import { isImagePath, listenForDrops, pickImages } from "$lib/dragdrop";
  import { t } from "$lib/i18n/index.svelte";

  import { toast } from "$lib/stores/toast.svelte";

  let { onpaths }: { onpaths: (paths: string[]) => void } = $props();
  let hover = $state(false);

  $effect(() =>
    listenForDrops({
      onhover: (h) => (hover = h),
      ondrop: (paths) => {
        const imgs = paths.filter(isImagePath);
        if (imgs.length === 0) toast.show(t("drop.badType"));
        else onpaths(imgs);
      },
    }),
  );

  async function choose() {
    const picked = await pickImages();
    if (picked.length) onpaths(picked);
  }
</script>

<div class="zone" class:hover>
  <p class="serif">{t("drop.title")}</p>
  <p class="label">{t("drop.hint")}</p>
  <button class="btn" onclick={choose}>{t("drop.choose")}</button>
</div>

<style>
  .zone {
    border: 1px dashed var(--line);
    border-radius: var(--radius);
    padding: var(--space-7) var(--space-5);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    text-align: center;
    transition:
      background var(--dur),
      border-color var(--dur);
  }
  .zone.hover {
    background: var(--paper-2);
    border-color: var(--accent);
    border-style: solid;
  }
  .serif {
    font-family: var(--font-title);
    font-size: var(--size-4);
  }
  .btn {
    margin-top: var(--space-2);
  }
</style>
