# Partgeist — plan

**Goal.** A macOS app that is a Claude-powered catalogue of electronic, music and other
technical parts. Photograph a part → Claude identifies it, files it in a category, writes a
short plain-language card (what it is, what it is used for, how to recognise it) → the app
tracks counts, builds, notes, and lets you chat about any item. Built to help a beginner
learn the parts, not just store them.

**Non-goals (v1).** Cloud sync, multi-user, auto-updater, barcode/datasheet scraping,
semantic (embedding) search.

## Decisions (2026-11-12, with Alina)

| Topic | Decision | Why |
|---|---|---|
| AI backend | Claude Code CLI (`claude -p`) spawned as a subprocess | Runs on the existing Claude subscription, no API key. Per-item chats are real resumable sessions. |
| UI stack | Tauri v2: Rust core + Svelte 5/TypeScript frontend | Typography-heavy minimal design is far easier in a web view; all logic stays in Rust. |
| Blueprint image | Local edge-detection sketch (Rust `imageproc`, Canny) | Zero tokens, instant, shows the actual part in hand. Original photo kept and viewable. |
| Name | Partgeist | — |
| Models | Settings: `default` (CLI default) / sonnet / opus / haiku, per task | User's call; the CLI default respects their Claude Code config. |

## Token-efficiency rules (critical)

1. **One structured call per identification.** `--json-schema` forces a compact JSON card; no
   follow-up calls. Photo is downscaled to ≤1024 px before Claude reads it.
2. **Nothing speculative.** Deep explanations ("Explain in depth") are generated only on click
   and cached in the DB forever. Chat only when the user types.
3. **Tool schemas stripped.** Identification runs with `--tools Read` only; chat and deep-dive
   run with `--tools ""`; `--strict-mcp-config` removes every MCP server's tool list from the
   system prompt.
4. **Fresh, compact chat context.** Chat sessions do not inherit the image-analysis session.
   The item card (~200 tokens) is the whole system prompt (`--system-prompt` replaces Claude Code's ~10k-token default); `--resume` carries the
   rest.
5. **Catalogue-aware dedup, cheaply.** The analysis prompt includes only `id | title |
   part_number` of existing items (capped), so Claude can point at an existing item instead of
   creating a twin; a local fuzzy match is the second opinion.
6. **Cost visible.** Every job stores `cost_usd` / tokens from the CLI's JSON output; Settings
   shows totals.
7. **Own system prompt.** `--system-prompt` replaces Claude Code's default agent prompt.
   Measured on the NE555 test photo: 19.3k → 11.0k input tokens per identification.

Measured 2026-11-12 (Claude Code default model = Fable 5.1): identification ≈ 11k in / 0.6k out,
≈ $0.15, 16 s. Remaining overhead is the Read tool round-trip and the image itself (~1.1k).
M2 idea: feed the image as a content block via `--input-format stream-json` with `--tools ""`.

## Architecture

```
apps/desktop/src        Svelte 5 UI (routes: home search, category grid, item page, add flow,
                        builds, settings). Talks to Rust only via typed Tauri commands.
apps/desktop/src-tauri  Thin Tauri shell: commands/*.rs map 1:1 to core services; emits
                        `job-updated` events.
crates/core             partgeist-core: SQLite (rusqlite, FTS5), image variants + sketch,
                        Claude runner (subprocess), durable job queue, catalogue services.
crates/cli              partgeist: dev CLI (sketch / analyze / search) for testing without GUI.
```

**Survives app restarts mid-job.** Jobs are rows in SQLite; each `claude` subprocess is spawned
in its own process group with stdout redirected to `jobs/<id>/stdout.json`. Quitting or
rebuilding the app does not kill it; on next launch the reconciler re-attaches to live pids
and ingests finished outputs. So the app can be updated while analyses run.

**Data dir.** `~/Library/Application Support/com.partgeist.desktop/` → `partgeist.db`,
`images/<image_id>/{original.*, analysis.jpg, thumb.jpg, sketch.png}`, `jobs/<job_id>/`.

## Data model

categories (tree) · items (title, part_number, description, used_for, identifiers[], deep_dive,
count, category, primary_image) · images · notes (user | chat) · chat_sessions (item ↔ claude
session id) · chat_messages · builds · build_items · jobs · settings · items_fts (FTS5).

## Design language

Paper/ink. Light: `#FAFAF7` on `#141414`; dark: `#141414` on `#ECEBE4`. 1 px ink borders, no
shadows, 2 px radii, one accent (oxide `#B5452B`) used sparingly. Fonts bundled (OFL):
**Instrument Serif** for titles, **Inter** for body, **JetBrains Mono** for labels, counts,
part numbers and breadcrumbs. Left sidebar: category tree. Main: search bar on home; 3-column
grid for categories; item page with sketch/photo toggle, card, notes, deep dive, chat drawer.

## Milestones

- **M1 (this PR)** — everything above, end to end: add-by-photo, identify, dedup, grid, item
  page, counts, notes, deep dive, chat, builds (minimal), settings, light/dark, CI.
- **M2** — streaming chat, "Ask the catalogue" (Claude answers "what do I have that can…"),
  category management UI, CSV export, image-as-content-block input (drop the Read tool turn).
- **M3** — Tauri updater + signed builds, datasheet links, multi-photo per item, iCloud backup.
