# Decisions

Short log of choices that are not obvious from the code. Newest first.

## 2026-11-12 — `used_for` is optional
Alina: self-explanatory items (a screwdriver) do not need a "used for" paragraph, but every
electronic part does because she is learning. The identification prompt tells Claude the rule;
the schema makes `used_for` nullable; the UI hides the section when null.

## 2026-11-12 — Claude Code CLI instead of the Anthropic API
Runs on the existing subscription, no key management, and per-item chats are real resumable
sessions (`--resume`). Cost: each call carries Claude Code's own system prompt; mitigated with
`--tools ""`/`--tools Read`, `--strict-mcp-config`, `--max-turns`, `--max-budget-usd`.

## 2026-11-12 — Detached subprocesses + SQLite jobs for restart-safety
Requirement: update the app while analyses run. `claude` is spawned in its own process group
with stdout to `jobs/<id>/stdout.json`; the worker polls pids and files. A rebuilt app ingests
whatever finished in its absence. Simpler than a separate daemon.

## 2026-11-12 — Local Canny sketch as the main image
Zero tokens, deterministic, and it depicts the exact part in hand (legs, notches, markings),
which is what the owner needs to match against. Original photo is kept and viewable.

## 2026-11-12 — Fresh chat sessions with a compact item card
Chat does not resume the identification session (that would re-read ~1 000 image tokens per
turn). The item card (~200 tokens) is the entire system prompt (`--system-prompt` replaces Claude Code's default, measured at ~19k input tokens per call before the switch); `--resume` carries the
conversation.

## 2026-11-12 — Tauri v2 + Svelte 5 over pure-Rust UI
Typography-led minimal design (serif titles, mono labels, bundled web fonts, markdown chat) is
cheap in a web view and expensive in egui/iced. All logic stays in Rust; the UI only renders.

## 2026-11-12 — Types generated from Rust (`ts-rs`)
`models.rs` is the single source of truth for the IPC contract; `pnpm gen:types` writes
`apps/desktop/src/lib/types/*.ts`.

## 2026-11-12 — FTS row rebuilt in code, not triggers
`reindex_item` concatenates notes and identifiers into one FTS row per item. Easier to reason
about than six triggers and keeps all index logic in `search.rs`.
