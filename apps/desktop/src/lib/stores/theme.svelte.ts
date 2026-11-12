import { getSettings, saveSettings } from "$lib/api";
import { run } from "./toast.svelte";

export type ThemeMode = "system" | "light" | "dark";
const order: ThemeMode[] = ["system", "light", "dark"];
const media = window.matchMedia("(prefers-color-scheme: dark)");

class ThemeStore {
  mode = $state<ThemeMode>("system");

  constructor() {
    media.addEventListener("change", () => this.apply());
    this.apply();
  }

  async init(): Promise<void> {
    const s = await run(getSettings());
    if (s && order.includes(s.theme as ThemeMode)) this.mode = s.theme as ThemeMode;
    this.apply();
  }

  async set(mode: ThemeMode): Promise<void> {
    this.mode = mode;
    this.apply();
    const s = await run(getSettings());
    if (s) await run(saveSettings({ ...s, theme: mode }));
  }

  cycle(): void {
    const next = order[(order.indexOf(this.mode) + 1) % order.length] ?? "system";
    void this.set(next);
  }

  private apply(): void {
    const dark = this.mode === "dark" || (this.mode === "system" && media.matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  }
}

export const theme = new ThemeStore();
