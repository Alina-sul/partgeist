import { getSettings } from "$lib/api";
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
