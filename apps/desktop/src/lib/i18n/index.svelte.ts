import { getSettings, requestMissingTranslations, saveSettings } from "$lib/api";
import { categories } from "$lib/stores/categories.svelte";
import { jobs } from "$lib/stores/jobs.svelte";
import { run } from "$lib/stores/toast.svelte";
import type { Language } from "$lib/types";
import { en, type Key } from "./en";
import { he } from "./he";

export type { Key };

const dicts: Record<Language, Record<Key, string>> = { en, he };

class I18nStore {
  lang = $state<Language>("en");

  get dir(): "ltr" | "rtl" {
    return this.lang === "he" ? "rtl" : "ltr";
  }

  async init(): Promise<void> {
    const s = await run(getSettings());
    if (s) this.set(s.language);
  }

  /** Switches language and flips the document direction; takes effect immediately. */
  set(lang: Language): void {
    this.lang = lang;
    document.documentElement.lang = lang;
    document.documentElement.dir = this.dir;
  }

  /** Persists the choice, applies it, and refreshes language-dependent data. */
  async switchTo(lang: Language): Promise<void> {
    const s = await run(getSettings());
    if (!s) return;
    const saved = await run(saveSettings({ ...s, language: lang }));
    if (!saved) return;
    this.set(saved.language);
    await categories.refresh();
    // Items written in the other language get translated now, not one by one on visit.
    const queued = await run(requestMissingTranslations());
    for (const j of queued ?? []) jobs.put(j);
  }

  t(key: Key, params?: Record<string, string | number>): string {
    let s: string = dicts[this.lang][key];
    if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
    return s;
  }

  /** `one` for n === 1, `many` otherwise; both may use `{n}`. */
  n(one: Key, many: Key, n: number): string {
    return this.t(n === 1 ? one : many, { n });
  }
}

export const i18n = new I18nStore();

/** Reactive: re-evaluates wherever it is read when the language changes. */
export const t = (key: Key, params?: Record<string, string | number>): string =>
  i18n.t(key, params);
