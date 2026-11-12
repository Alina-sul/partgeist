// File drag-drop from Finder and the image picker, shared by DropZone and ImagePanel.
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";

export const IMAGE_EXT = ["jpg", "jpeg", "png", "webp", "tif", "tiff"];

export const isImagePath = (p: string): boolean =>
  IMAGE_EXT.includes(p.split(".").pop()?.toLowerCase() ?? "");

interface DropHandlers {
  onhover?: (hovering: boolean) => void;
  ondrop: (paths: string[]) => void;
}

/**
 * Subscribes to the webview's drag-drop events. Returns a cleanup function; call it from an
 * `$effect` teardown. Events are webview-wide, so mount one listener per page.
 */
export function listenForDrops({ onhover, ondrop }: DropHandlers): () => void {
  let unlisten: (() => void) | undefined;
  let cancelled = false;
  void getCurrentWebview()
    .onDragDropEvent((e) => {
      if (e.payload.type === "enter" || e.payload.type === "over") onhover?.(true);
      else if (e.payload.type === "leave") onhover?.(false);
      else if (e.payload.type === "drop") {
        onhover?.(false);
        ondrop(e.payload.paths);
      }
    })
    .then((u) => {
      if (cancelled) u();
      else unlisten = u;
    });
  return () => {
    cancelled = true;
    unlisten?.();
  };
}

/** Opens the system picker for one or more photos. Empty array when cancelled. */
export async function pickImages(): Promise<string[]> {
  const picked = await open({
    multiple: true,
    directory: false,
    filters: [{ name: "Images", extensions: IMAGE_EXT }],
  });
  if (!picked) return [];
  return Array.isArray(picked) ? picked : [picked];
}
