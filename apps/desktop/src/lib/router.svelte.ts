// Hand-rolled hash router. `router.current` is reactive; `navigate()` changes the hash.

export type RouteName =
  "home" | "category" | "item" | "add" | "builds" | "build" | "settings" | "activity" | "notfound";

export interface Route {
  name: RouteName;
  params: Record<string, string>;
  query: URLSearchParams;
}

const patterns: Array<[RouteName, RegExp]> = [
  ["home", /^\/?$/],
  ["category", /^\/c\/([^/]+)$/],
  ["item", /^\/i\/([^/]+)$/],
  ["add", /^\/add$/],
  ["builds", /^\/builds$/],
  ["build", /^\/builds\/([^/]+)$/],
  ["settings", /^\/settings$/],
  ["activity", /^\/activity$/],
];

function parse(hash: string): Route {
  const raw = hash.replace(/^#/, "") || "/";
  const [path = "/", search = ""] = raw.split("?");
  const query = new URLSearchParams(search);
  for (const [name, re] of patterns) {
    const m = path.match(re);
    if (m) return { name, params: m[1] ? { id: decodeURIComponent(m[1]) } : {}, query };
  }
  return { name: "notfound", params: {}, query };
}

class Router {
  current = $state<Route>(parse(location.hash));

  constructor() {
    window.addEventListener("hashchange", () => {
      this.current = parse(location.hash);
      document.querySelector("main")?.scrollTo({ top: 0 });
    });
  }
}

export const router = new Router();

export function navigate(path: string): void {
  location.hash = path.startsWith("#") ? path : `#${path}`;
}

export const href = (path: string): string => `#${path}`;
