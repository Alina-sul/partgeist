import { dataDir } from "$lib/api";

class PathStore {
  dir = $state<string | null>(null);

  async init(): Promise<void> {
    if (this.dir === null) this.dir = await dataDir();
  }
}

export const paths = new PathStore();
