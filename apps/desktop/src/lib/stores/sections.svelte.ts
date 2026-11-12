// Open/closed state of collapsible page sections, per page, remembered across launches.

const KEY = "partgeist.sections";
type PageState = Record<string, boolean>;

function load(): Record<string, PageState> {
  try {
    const raw = localStorage.getItem(KEY);
    return raw ? (JSON.parse(raw) as Record<string, PageState>) : {};
  } catch {
    return {};
  }
}

class SectionStore {
  state = $state<Record<string, PageState>>(load());
  private known: Record<string, Set<string>> = {};

  /** Sections announce themselves so collapse/expand-all know what exists on the page. */
  register(page: string, id: string): void {
    (this.known[page] ??= new Set()).add(id);
  }

  isOpen(page: string, id: string, fallback: boolean): boolean {
    return this.state[page]?.[id] ?? fallback;
  }

  set(page: string, id: string, open: boolean): void {
    this.state = { ...this.state, [page]: { ...this.state[page], [id]: open } };
    this.persist();
  }

  toggle(page: string, id: string, fallback: boolean): void {
    this.set(page, id, !this.isOpen(page, id, fallback));
  }

  collapseAll(page: string): void {
    this.setAll(page, false);
  }

  expandAll(page: string): void {
    this.setAll(page, true);
  }

  private setAll(page: string, open: boolean): void {
    const next: PageState = {};
    for (const id of this.known[page] ?? []) next[id] = open;
    this.state = { ...this.state, [page]: next };
    this.persist();
  }

  private persist(): void {
    try {
      localStorage.setItem(KEY, JSON.stringify(this.state));
    } catch {
      // Private mode or blocked storage: state still works for this session.
    }
  }
}

export const sections = new SectionStore();
