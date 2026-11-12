<script lang="ts">
  import { fileUrl } from "$lib/api";
  import { isImagePath, listenForDrops, pickImages } from "$lib/dragdrop";
  import { toast } from "$lib/stores/toast.svelte";
  import type { ImageRecord } from "$lib/types";

  interface Props {
    images: ImageRecord[];
    primaryId: string | null;
    onsetprimary?: (imageId: string) => void;
    /** When set, photos can be added by picker or by dropping files on the panel. */
    onaddphotos?: (paths: string[]) => void;
  }
  let { images, primaryId, onsetprimary, onaddphotos }: Props = $props();

  let mode = $state<"sketch" | "photo">("sketch");
  let selectedId = $state<string | null>(null);
  let hover = $state(false);

  $effect(() => {
    if (!onaddphotos) return;
    return listenForDrops({
      onhover: (h) => (hover = h),
      ondrop: (paths) => {
        const imgs = paths.filter(isImagePath);
        if (imgs.length === 0) toast.show("Drop JPEG, PNG, WebP or TIFF photos.");
        else onaddphotos(imgs);
      },
    });
  });

  async function choose() {
    const picked = await pickImages();
    if (picked.length) onaddphotos?.(picked);
  }

  const current = $derived(
    images.find((i) => i.id === (selectedId ?? primaryId)) ?? images[0] ?? null,
  );
  const src = $derived(
    current ? fileUrl(mode === "sketch" ? current.sketchPath : current.originalPath) : null,
  );
</script>

<div class="panel">
  <div class="frame" class:photo={mode === "photo"} class:hover>
    {#if src}
      <img class={mode === "sketch" ? "sketch" : ""} {src} alt="" />
    {:else}
      <span class="label">no image yet</span>
    {/if}
  </div>
  <div class="controls">
    <div class="seg mono">
      <button class:on={mode === "sketch"} onclick={() => (mode = "sketch")}>Blueprint</button>
      <button class:on={mode === "photo"} onclick={() => (mode = "photo")}>Photo</button>
    </div>
    <div class="actions">
      {#if current && onsetprimary && current.id !== primaryId}
        <button class="link" onclick={() => onsetprimary?.(current.id)}>make primary</button>
      {/if}
      {#if onaddphotos}
        <button class="link" onclick={choose}>add photo…</button>
      {/if}
    </div>
  </div>
  {#if images.length > 1}
    <div class="gallery">
      {#each images as img (img.id)}
        <button
          class="thumb"
          class:on={img.id === current?.id}
          onclick={() => (selectedId = img.id)}
          aria-label="show image"
        >
          <img class="sketch" src={fileUrl(img.sketchPath)} alt="" />
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
  .frame {
    aspect-ratio: 1;
    border: var(--border);
    border-radius: var(--radius);
    background: #fff;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  :global(:root[data-theme="dark"]) .frame {
    background: #0e0e0e;
  }
  .frame.photo {
    background: var(--paper-2);
  }
  .frame.hover {
    border-color: var(--accent);
    border-style: dashed;
  }
  .actions {
    display: flex;
    gap: var(--space-3);
  }
  .frame img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .seg {
    display: inline-flex;
    border: var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .seg button {
    border: 0;
    background: none;
    padding: 4px 12px;
    font-size: var(--size-0);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    cursor: pointer;
    color: var(--ink-2);
  }
  .seg button + button {
    border-left: var(--border);
  }
  .seg button.on {
    background: var(--ink);
    color: var(--paper);
  }
  .gallery {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .thumb {
    width: 56px;
    height: 56px;
    padding: 0;
    border: var(--border-soft);
    border-radius: var(--radius);
    background: #fff;
    cursor: pointer;
    overflow: hidden;
  }
  :global(:root[data-theme="dark"]) .thumb {
    background: #0e0e0e;
  }
  .thumb.on {
    border-color: var(--accent);
  }
  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
