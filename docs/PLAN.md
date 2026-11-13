# Partgeist — plan

**Goal.** A macOS app that is a Claude-powered catalogue of electronic, music and other
technical parts. Photograph a part → Claude identifies it, files it in a category, writes a
short plain-language card (what it is, what it is used for, how to recognise it) → the app
tracks counts, builds, notes, and lets you chat about any item. Built to help a beginner
learn the parts, not just store them.

**Non-goals (v1).** Cloud sync, multi-user, auto-updater, barcode/datasheet scraping,
semantic (embedding) search. (Phone access is in scope since M3, but as a thin client of the
Mac, not as a second database: see "Phone" below.)

## Decisions (2026-11-12, with Alina)

| Topic | Decision | Why |
|---|---|---|
| AI backend | Claude Code CLI (`claude -p`) spawned as a subprocess | Runs on the existing Claude subscription, no API key. Per-item chats are real resumable sessions. |
| UI stack | Tauri v2: Rust core + Svelte 5/TypeScript frontend | Typography-heavy minimal design is far easier in a web view; all logic stays in Rust. |
| Blueprint image | SVG technical drawing drawn by Claude from the identification (one text-only call) | A Canny edge filter of a blurry phone photo was not a blueprint. Photos are never stored. |
| Name | Partgeist | — |
| Language | Setting `en` / `he`: UI strings, RTL layout, and the language Claude writes prose in | Alina reads Hebrew; part numbers, pin names, units and category names stay English so dedup and search keep working. |
| Item text style | Beginner prose: short paragraphs, professional terms explained once and marked `[[term]]`; the UI renders markers as hover-to-ask links into the item chat | Dense descriptions were hard for Alina to read; marked terms let her ask without typing. Old items are upgraded by a paid `rewrite` job, not a migration |
| Models | Settings: `default` (CLI default) / sonnet / opus / haiku, per task | User's call; the CLI default respects their Claude Code config. |
| Phone (2026-11-13) | The Mac app embeds a small HTTP server (`crates/server`, axum); the same Svelte UI runs in the phone's browser as a PWA, picks its transport at runtime (Tauri IPC inside the window, `fetch` + SSE in a browser), uploads camera photos to the Mac. Reached over Tailscale. | Claude Code CLI only runs on the Mac, so the Mac must stay the single brain and database. One DB on the Mac means no sync. A native iOS app would still need this server and adds signing/App Store cost. |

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
8. **Image as a content block.** The photo is sent inside a `stream-json` user message, so no
   Read tool, no tool schemas, one turn.
9. **Language rule is one sentence.** Hebrew mode appends a single sentence to the system prompt;
   English appends nothing. Hebrew output costs roughly 2× the output tokens of English.
10. **Blueprint drawn once.** One text-only call per new item (title + description in, SVG out),
   cached on disk; redrawn only when the user clicks "redraw".

Measured 2026-11-12 on the NE555 test photo, input tokens per identification:
19.3k (append to default prompt + Read tool) → 11.0k (own system prompt) → **4.8k** (image as
content block). With Sonnet: ≈ $0.024 per identification, ≈ $0.035 per blueprint (≈ 2.3k output
tokens of SVG), ≈ $0.02 per chat turn, ≈ $0.02 per catalogue question.

## Architecture

```
apps/desktop/src        Svelte 5 UI (routes: home search, category grid, item page, add flow,
                        builds, settings). Talks to Rust only via typed Tauri commands.
apps/desktop/src-tauri  Thin Tauri shell: commands/*.rs map 1:1 to core services; emits
                        `job-updated` events; starts the HTTP server for phones.
crates/server           partgeist-server: axum HTTP mirror of the commands (`POST /api/call/<name>`),
                        photo upload, SSE job events, blueprint/photo file serving, embedded UI.
crates/core             partgeist-core: SQLite (rusqlite, FTS5), photo staging + SVG blueprints,
                        Claude runner (subprocess), durable job queue, catalogue services.
crates/cli              partgeist: dev CLI (analyze / sketch / chat / ask / search) for testing without GUI.
```

**Survives app restarts mid-job.** Jobs are rows in SQLite; each `claude` subprocess is spawned
in its own process group with stdout redirected to `jobs/<id>/stdout.json`. Quitting or
rebuilding the app does not kill it; on next launch the reconciler re-attaches to live pids
and ingests finished outputs. So the app can be updated while analyses run.

**Data dir.** `~/Library/Application Support/com.partgeist.desktop/` → `partgeist.db`,
`images/<item_id>/sketch.svg`, `photos/` (staged for identification, deleted on resolve), `jobs/<job_id>/`.

## Data model

categories (tree, grown from proposals, not seeded) · items (title, part_number, description, used_for, deep_dive, count,
category, sketch_path, color, language; description/used_for carry `[[term]]` markers) · item_translations (item × lang, cleared on edit) · notes (user | chat) · chat_sessions (item ↔ claude
session id) · chat_messages · builds · build_items · jobs · settings · items_fts (FTS5).

## Design language

Paper/ink. Light: `#FAFAF7` on `#141414`; dark: `#141414` on `#ECEBE4`. 1 px ink borders, no
shadows, 2 px radii, one accent (electric violet `#7C3AED`, `#8B5CF6` in dark) used sparingly.
One bundled font (OFL): **JetBrains Mono** for everything, titles at weight 500, body at 400. Left sidebar: category tree. Main: search bar on home; 3-column
grid for categories; item page with blueprint, card, notes, deep dive, chat drawer.

## Milestones

- **M1 (PR #1, merged 2026-11-12)** — add-by-photo, identify, dedup, grid, item page, counts,
  notes, deep dive, chat, builds (minimal), settings, light/dark, CI.
- **M2 (PR #2)** — streaming chat, "Ask the catalogue", image-as-content-block input, category
  management in the sidebar, extra photos per item, builds that take parts out of stock,
  JSON/CSV export, Sonnet default, tag-triggered release workflow, CLI `chat`/`ask`/`--save`.
- **M3 — phone (2026-11-13, in progress)** — three PRs on top of each other:
  1. `crates/server`: HTTP mirror of every command, multipart photo upload, SSE job events,
     `/files` for blueprints and staged photos, embedded UI; started by the Tauri app and by
     `partgeist serve`. Binds to `127.0.0.1:7433` (override `PARTGEIST_LISTEN`); Tailscale
     Serve puts HTTPS and device identity in front of it.
  2. UI transport chosen at runtime (Tauri IPC vs `fetch` + `EventSource`), web photo picker
     that uploads, PWA manifest + iOS home-screen metadata, browser-safe settings page.
  3. Phone layout: sidebar becomes a drawer under 720 px, single-column grids, camera button
     (`capture="environment"`) on the Add page, touch-sized controls.
- **Later** — code signing + updater (needs an Apple Developer certificate), datasheet links,
  iCloud/backup automation, semantic search if keyword + ask prove insufficient.
