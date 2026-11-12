interface Toast {
  id: number;
  text: string;
}

class ToastStore {
  list = $state<Toast[]>([]);
  private seq = 0;

  show(text: string, ms = 4500): void {
    const id = ++this.seq;
    this.list = [...this.list, { id, text }];
    setTimeout(() => this.dismiss(id), ms);
  }

  error(e: unknown): void {
    this.show(typeof e === "string" ? e : e instanceof Error ? e.message : String(e), 7000);
  }

  dismiss(id: number): void {
    this.list = this.list.filter((t) => t.id !== id);
  }
}

export const toast = new ToastStore();

/** Awaits a command, surfaces failures as a toast, returns undefined on failure. */
export async function run<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    toast.error(e);
    return undefined;
  }
}
