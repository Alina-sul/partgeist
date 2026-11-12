<script lang="ts">
  import { isImagePath, listenForDrops, pickImages } from "$lib/dragdrop";
  import { toast } from "$lib/stores/toast.svelte";

  let { onpaths }: { onpaths: (paths: string[]) => void } = $props();
  let hover = $state(false);

  $effect(() =>
    listenForDrops({
      onhover: (h) => (hover = h),
      ondrop: (paths) => {
        const imgs = paths.filter(isImagePath);
        if (imgs.length === 0) toast.show("Drop JPEG, PNG, WebP or TIFF photos.");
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
  <p class="serif">Drop a photo of the part here</p>
  <p class="label">one part per photo · jpeg, png, webp, tiff</p>
  <button class="btn" onclick={choose}>Choose photo…</button>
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
