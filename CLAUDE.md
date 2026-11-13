# Partgeist

macOS catalogue for electronic, music and other technical parts. Photo → Claude identifies
and files it → plain-language card, counts, builds, notes, per-item chat. Rust core, Tauri v2
shell, Svelte 5 UI. Claude is reached through the **Claude Code CLI** (`claude -p`), not the
API. Plan and decisions: `docs/PLAN.md`, `docs/DECISIONS.md`.

## Layout

| Path | What |
|---|---|
| `crates/core` | `partgeist-core`: SQLite (rusqlite + FTS5), photo staging + Claude-drawn SVG blueprints, Claude runner, durable job worker, `Partgeist` service façade. No UI deps. |
| `crates/server` | `partgeist-server`: axum HTTP mirror of the commands (`POST /api/call/<name>`, same camelCase args as IPC), `POST /api/photos` upload, `GET /api/events` SSE, `/files` for blueprints/staged photos, embedded `apps/desktop/dist`. Phones use it; the desktop app starts it. `dispatch.rs` must list every Tauri command. |
| `crates/cli` | `partgeist` dev CLI: `analyze`, `sketch`, `translate`, `rewrite`, `chat`, `ask`, `search`, `categories`, `usage`, `serve`. Fastest way to test without the GUI. |
| `apps/desktop/src-tauri` | Tauri shell. `commands/*.rs` are thin 1:1 wrappers over `Partgeist`; `lib.rs` wires state + emits `job-updated`. |
| `apps/desktop/src` | Svelte 5 UI. `lib/api.ts` = typed IPC wrappers; `lib/types/` = **generated** from Rust (`pnpm gen:types`), never hand-edit. `styles/tokens.css` = all visual constants. |
| `crates/core/tests` | Integration tests (catalogue, Claude output parsing). |

## Commands (quiet variants)

```sh
cargo clippy --workspace --all-targets -- -D warnings 2>&1 | grep -E '^(error|warning)' -A6
cargo test --workspace 2>&1 | grep -E '^(test result|.*FAILED|error)'
cargo fmt --all -- --check
cd apps/desktop && pnpm -s check && pnpm -s format:check     # svelte-check + prettier
cd apps/desktop && pnpm -s gen:types                          # after changing crates/core/src/models.rs
cd apps/desktop && pnpm tauri dev                             # run the app
cd apps/desktop && pnpm tauri build                           # .app + .dmg in src-tauri/target/release/bundle
cargo run -q -p partgeist -- --data-dir /tmp/pg analyze front.jpg back.jpg --save   # identify from 1+ photos (+ save + blueprint)
cargo run -q -p partgeist -- --data-dir /tmp/pg sketch <item-id>            # redraw an item's blueprint
cargo run -q -p partgeist -- --data-dir /tmp/pg translate <item-id>         # translate into the settings language
cargo run -q -p partgeist -- --data-dir /tmp/pg rewrite <item-id>           # rewrite in the beginner style ([[term]] markers)
cargo run -q -p partgeist -- --data-dir /tmp/pg chat <item-id> "question"   # streamed chat
cargo run -q -p partgeist -- --data-dir /tmp/pg ask "what can blink an LED"  # ask the catalogue
cargo run -q -p partgeist -- --data-dir /tmp/pg serve                       # headless HTTP server (phones)
curl -s localhost:7433/api/call/list_categories -X POST                     # poke the server
```

## Rules specific to this repo

- **Token efficiency is a feature.** Every Claude call goes through `crates/core/src/claude/`.
  Prompts live only in `prompts.rs`; keep them short. New calls must: use `--tools ""` unless a
  tool is truly needed, pass `--strict-mcp-config`, set `--max-turns`, and never run
  speculatively (only on explicit user action). Cache anything reusable in the DB.
- **Models type contract.** `crates/core/src/models.rs` → `pnpm gen:types` → UI. Change the
  Rust struct, regenerate, then fix the UI. Commands return `Result<T, String>`.
- **Jobs are durable.** Never do Claude work inline in a command; insert a job and let the
  worker (`jobs/mod.rs`) run it. Job outputs are ingested in `jobs/ingest.rs`.
- **Constants** go in `crates/core/src/config.rs`; CSS constants in `styles/tokens.css`.
- **Item text is beginner prose with `[[term|hint]]` markers** (`claude::STYLE_RULE`). The UI renders
  it with `RichText.svelte` (paragraphs; hover shows the hint, then offers to ask Claude); strip markers with `richtext.plain`
  anywhere else. Never add other markup to description/used_for.
- **Every UI string goes through `src/lib/i18n`** (`t("key")`, dictionaries `en.ts` + `he.ts` with
  identical keys). Layout uses logical CSS properties (`inline-start`, not `left`) so RTL works.
- **Schema changes** need both `db/schema.sql` (fresh DBs) and a `MIGRATIONS` entry in
  `db/mod.rs` (existing DBs), plus a test in `tests/catalog.rs`.
- **No secrets.** There is no API key; the CLI uses the user's Claude Code login. Nothing to
  put in `.env`.
- Data dir: `~/Library/Application Support/com.partgeist.desktop/`. Delete it to reset.
- **Phone access.** The app listens on `127.0.0.1:7433` (`PARTGEIST_LISTEN` overrides). No auth
  of its own: expose it with `tailscale serve --bg 7433`, never by port-forwarding. Adding a
  Tauri command means adding its arm in `crates/server/src/dispatch.rs` too.
- `crates/server` embeds `apps/desktop/dist` at compile time: run `pnpm -C apps/desktop build`
  once before `cargo build` on a fresh clone (CI writes a placeholder).
- Dev note: quit the installed app before running CLI jobs against its data dir; both workers
  poll the same `jobs` table and the app (possibly an older build) may claim the job first.
- Dev note: `claude` refuses to start inside another Claude Code session; the runner strips
  `CLAUDECODE` from the env so `partgeist analyze` works from a Claude Code terminal too.
