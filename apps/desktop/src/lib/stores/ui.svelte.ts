import type { Crumb } from "$lib/types";

/** Page-level chrome the layout renders: breadcrumb trail. Pages set it on load. */
class UiStore {
  crumbs = $state<Crumb[]>([]);

  setCrumbs(crumbs: Crumb[]): void {
    this.crumbs = crumbs;
  }
}

export const ui = new UiStore();
