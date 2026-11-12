# partgeist-core

UI-free heart of Partgeist. `Partgeist` (catalog.rs) is the only type the shells use.

| Module | Responsibility |
|---|---|
| `db/` | SQLite via rusqlite. One file per table family; `search.rs` owns the FTS5 index (`reindex_item`). `schema.sql` is applied idempotently on open. |
| `models.rs` | Domain structs; `ts-rs` exports them to the UI. Change here → `pnpm gen:types`. |
| `images/` | Import a photo, write `analysis.jpg` (≤1024 px for Claude), `thumb.jpg`, `sketch.png` (Canny blueprint). |
| `claude/` | `runner.rs` spawns `claude -p` detached with the prompt on stdin; `prompts.rs` holds every prompt; `output.rs` parses the CLI's JSON. |
| `jobs/` | Durable queue: rows in `jobs`, worker thread launches/reaps processes, `ingest.rs` turns outputs into DB state. |
| `catalog.rs` | Service façade + cross-cutting rules (analysis decisions, deletes). |
| `seed.rs` | Default category tree. `config.rs`: every tunable constant. `paths.rs`: data dir layout. |

Tests: `tests/catalog.rs` (DB + images + decisions), `tests/claude_output.rs` (CLI output + prompt shape).
