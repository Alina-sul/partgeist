<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { open } from "@tauri-apps/plugin-dialog";
  import { toast } from "$lib/stores/toast.svelte";

  let { onpaths }: { onpaths: (paths: string[]) => void } = $props();
  let hover = $state(false);

  const IMAGE_EXT = ["jpg", "jpeg", "png", "webp", "tif", "tiff"];
  const isImage = (p: string) => IMAGE_EXT.includes(p.split(".").pop()?.toLowerCase() ?? "");

  $effect(() => {
    let unlisten: (() => void) | undefined;
    void getCurrentWebview()
      .onDragDropEvent((e) => {
        if (e.payload.type === "enter" || e.payload.type === "over") hover = true;
        else if (e.payload.type === "leave") hover = false;
        else if (e.payload.type === "drop") {
          hover = false;
          const imgs = e.payload.paths.filter(isImage);
          if (imgs.length === 0) toast.show("Drop JPEG, PNG, WebP or TIFF photos.");
          else onpaths(imgs);
        }
      })
      .then((u) => (unlisten = u));
    return () => unlisten?.();
  });

  async function choose() {
    const picked = await open({
      multiple: true,
      directory: false,
      filters: [{ name: "Images", extensions: IMAGE_EXT }],
    });
    if (!picked) return;
    onpaths(Array.isArray(picked) ? picked : [picked]);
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
