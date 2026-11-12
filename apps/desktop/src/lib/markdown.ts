import { marked } from "marked";

marked.setOptions({ gfm: true, breaks: true });

/** Renders Claude's markdown. Inline scripts are blocked by the app's CSP; we still strip
 *  raw HTML tags that could render interactive content. */
export function renderMarkdown(src: string): string {
  const html = marked.parse(src, { async: false }) as string;
  return html.replace(/<\/?(script|iframe|object|embed|form|input|style)[^>]*>/gi, "");
}
