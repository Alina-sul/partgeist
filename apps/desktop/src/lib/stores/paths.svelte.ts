import { dataDir, fileUrl } from "$lib/api";

export type Variant = "sketch.png" | "thumb.jpg" | "analysis.jpg";

class PathStore {
  dir = $state<string | null>(null);

  async init(): Promise<void> {
    if (this.dir === null) this.dir = await dataDir();
  }

  /** Webview URL for a derived image variant, or null until the data dir is known. */
  imageUrl(imageId: string | null, variant: Variant): string | null {
    if (!imageId || this.dir === null) return null;
    return fileUrl(`${this.dir}/images/${imageId}/${variant}`);
  }
}

export const paths = new PathStore();
