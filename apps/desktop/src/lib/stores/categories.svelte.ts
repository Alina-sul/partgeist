import { listCategories } from "$lib/api";
import type { Category } from "$lib/types";
import { run } from "./toast.svelte";

export interface CategoryOption {
  id: string;
  label: string;
  depth: number;
  nameHe: string | null;
}

class CategoryStore {
  list = $state<Category[]>([]);
  roots = $derived(this.list.filter((c) => c.parentId === null));

  async refresh(): Promise<void> {
    const cats = await run(listCategories());
    if (cats) this.list = cats;
  }

  children(parentId: string): Category[] {
    return this.list.filter((c) => c.parentId === parentId);
  }

  byId(id: string): Category | undefined {
    return this.list.find((c) => c.id === id);
  }

  /** Items in a category plus its descendants. */
  subtreeCount(id: string): number {
    const own = Number(this.byId(id)?.itemCount ?? 0);
    return own + this.children(id).reduce((n, c) => n + this.subtreeCount(c.id), 0);
  }

  /** Flat, depth-first list for <select>s. */
  options(): CategoryOption[] {
    const out: CategoryOption[] = [];
    const walk = (parent: string | null, depth: number, prefix: string) => {
      for (const c of this.list.filter((x) => x.parentId === parent)) {
        const label = prefix ? `${prefix} / ${c.name}` : c.name;
        out.push({ id: c.id, label, depth, nameHe: c.nameHe });
        walk(c.id, depth + 1, label);
      }
    };
    walk(null, 0, "");
    return out;
  }
}

export const categories = new CategoryStore();
