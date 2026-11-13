# Decisions

Short log of choices that are not obvious from the code. Newest first.

## 2026-11-13 — Chat waits for the whole answer, then reveals it word by word
Live markdown streaming re-laid out the drawer on every delta and looked jumpy. The drawer now
shows typing dots until the job lands and animates the finished message in word-sized steps
(12–45 ms each, about 2.5 s for a long answer). The backend still streams; only the UI ignores
the deltas, so the stream store can go if nothing else uses it.

## 2026-11-13 — Local duplicate match requires the same numbers
Title similarity alone matched "1 µF 100 V" to the 47 µF 63 V capacitor (same words, other
values), so every correction brought back the same "you already have this" card while
Claude's own reading was right. `local_match` now also requires the digit runs of both titles
to agree, and the match card shows what Claude read so a wrong match is visible at once.

## 2026-11-13 — "Claude is wrong?" on the review card
A wrong match (a tray of black capacitors matched to the blue 47 µF one) needs a cheap way
back. The review card takes a one-line note and queues a new `analyze` job on the same photos
with `AnalyzeInput.correction` (rejected title + note) quoted in the prompt. The rejected job
stays as history; the new job owns the staged photos and the card is replaced in place.

## 2026-11-13 — Several photos per identification
Alina wanted to add more views of one part (back side, markings) so Claude has more to go on.
Dropped photos now wait in a tray on the Add page; "identify as one part" sends them all as
image blocks in one `analyze` job (`AnalyzeInput.photo_paths`), "one part per photo" keeps the
old behaviour. `jobs.photo_path` stays the first photo (the thumbnail); every staged photo is
deleted on resolve. No per-item photo storage: photos are still never kept.

## 2026-11-13 — Jobs can be stopped; every error offers try again / dismiss
`cancel_job` kills the `claude` process group (`setsid` child) and marks the row failed with
error `cancelled`; the worker reaps a child whose row is no longer `running` without ingesting.
Chat shows a stop button while Claude writes; a failed answer offers "try again" (requeues the
same job). Item-page job errors (rewrite, translation) and failed identifications offer try
again and dismiss/discard, so no error is ever stuck on screen. The hover-to-ask question is
sent once per seed under `untrack`: sending it inside a tracked effect re-fired on every job
update and looped the chat.

## 2026-11-13 — Item text is beginner prose with `[[term]]` markers
Alina found the first descriptions dense. One shared `STYLE_RULE` (appended to the analysis
and rewrite system prompts, honoured by the translation prompt) asks for short paragraphs,
plain sentences with professional terms explained once, and `[[term|explanation]]` around the words a
beginner may not know (the explanation lives only in the marker). The UI (`RichText.svelte`) turns paragraphs into `<p>` and terms into
hover targets: the bubble shows the explanation and an "ask claude for more" link that opens the
item chat with a seeded question.
Markers are plain text in the DB: search ignores the brackets, excerpts strip them. Existing
items are upgraded on demand with a `rewrite` job (same JSON shape as a translation; it
replaces the source text and clears cached translations) rather than a migration, since every
rewrite costs a Claude call. The rewrite prompt strips existing markers first and states the
"no inline definitions" rule in the user turn: with markers present, Sonnet only edited
minimally and kept sentences like "Radial-lead means…". Translate/rewrite get two turns
(`TEXT_MAX_TURNS`): with one, a thinking turn sometimes ended the run before the JSON.
Collapse/expand-all lives only in the sidebar menu; no refresh link, the job indicator is enough.

## 2026-11-13 — Items keep their source language; translations are cached per language
`items.language` records what Claude wrote in. Reading an item or a summary joins
`item_translations` on the *current* UI language (a subquery on `settings`), so grids and
search show the translation without any API change. The item page asks for a translation job
(`request_translation`, ≈ 150 output tokens, deduplicated against cached rows and in-flight
jobs) when the item's language differs and nothing is cached. Editing clears the cache.
The quick EN/עב toggle only writes the setting. Miriam Libre (not Cousine) renders Hebrew:
monospaced Hebrew looked wrong to Alina.

## 2026-11-13 — No predefined categories
The catalogue starts empty. Claude proposes an English path (1-3 levels) for each new part and
`category_for_path` creates what is missing; the user can rename or move things later.
Migration v5 deletes seeded categories that never received an item.

## 2026-11-13 — One optional colour per item
Claude reports `color` (`#rrggbb` or null) in the identification call, about eight output tokens,
only when colour identifies the part at a glance (LED, capacitor sleeve, wire). It is shown as a
small swatch on the blueprint corner and is editable; `color::normalise_hex` drops anything that
is not a hex colour. Schema v4.

## 2026-11-13 — Hebrew mode: one setting drives UI, direction and Claude's prose
`settings.language` (`en` | `he`). The worker reads it at launch time and appends one sentence to
the prose-producing system prompts (identification, chat, deep dive, ask); the sketch prompt
stays English because labels on a blueprint are technical. Category names stay English in the
database (Claude is told to reuse them) and the UI shows Hebrew labels for the seeded tree, so
switching language never rewrites data. JetBrains Mono has no Hebrew glyphs; Cousine is bundled
as the fallback family for them.

## 2026-11-13 — Claude draws the blueprint; photos are not kept; identifiers dropped
Alina reviewed the Canny sketch of a capacitor: a smudge, not a blueprint. Claude draws a
proper SVG technical drawing (body, pins, polarity, dimension line, pin labels) from the
identification in one text-only Sonnet call, ≈ $0.035, once per item, cached as
`images/<item_id>/sketch.svg`; "redraw" is the only way to spend again. The photo is only
staged for the identification call and deleted on resolve. The "how to recognise it" list was
noise for her and cost output tokens on every identification, so it is gone (schema v3).

## 2026-11-12 — Photo as an image content block, not via the Read tool
`--input-format stream-json` lets the prompt carry the JPEG inline, so identification runs
with `--tools ""` in one turn. Measured 11.0k → 4.8k input tokens. Side effect: output is
`stream-json`, so the parser finds the final `result` line.

## 2026-11-12 — Sonnet is the default model
Alina: token efficiency is critical. Sonnet identified the NE555 as well as Fable did at ~6× less
cost. Opus/Fable remain one click away in Settings.

## 2026-11-12 — Built builds take parts out of stock
A build is `planned` (just a list) or `built`. Flipping to built subtracts each part's quantity
from stock (clamped at zero); flipping back returns it; a built build's parts are frozen. One
transaction, idempotent.

## 2026-11-12 — Streaming via the job log, not a socket
Chat jobs run with `--include-partial-messages`; the worker re-reads `stdout.json` each poll and
emits the text so far as a `job-delta` event. No extra process plumbing and it survives restarts.

## 2026-11-12 — Schema migrations are a list of ALTERs
`schema.sql` describes fresh databases; `MIGRATIONS` in `db/mod.rs` upgrades older ones by
version. Keep both in sync when adding a column.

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

## 2026-11-12 — Local Canny sketch as the main image (superseded 2026-11-13)
Zero tokens and deterministic, but phone photos are too blurry for edge detection to read as a
blueprint. Replaced by Claude-drawn SVG, see above.

## 2026-11-12 — Fresh chat sessions with a compact item card
Chat does not resume the identification session (that would re-read ~1 000 image tokens per
turn). The item card (~200 tokens) is the entire system prompt (`--system-prompt` replaces Claude Code's default, measured at ~19k input tokens per call before the switch); `--resume` carries the
conversation.

## 2026-11-12 — Single mono font, violet accent
Alina reviewed the installed app: the serif/sans mix read as busy and the oxide orange felt
dated. Everything is now set in JetBrains Mono (the only bundled family) and the one accent is
an electric violet (periwinkle was tried first and read as pale). Sizes were pulled down a step because mono runs wide.

## 2026-11-12 — Tauri v2 + Svelte 5 over pure-Rust UI
Typography-led minimal design (mono type, 1 px borders, bundled web fonts, markdown chat) is
cheap in a web view and expensive in egui/iced. All logic stays in Rust; the UI only renders.

## 2026-11-12 — Types generated from Rust (`ts-rs`)
`models.rs` is the single source of truth for the IPC contract; `pnpm gen:types` writes
`apps/desktop/src/lib/types/*.ts`.

## 2026-11-12 — FTS row rebuilt in code, not triggers
`reindex_item` concatenates the item fields and its notes into one FTS row per item. Easier to reason
about than six triggers and keeps all index logic in `search.rs`.

## Phone access = Mac as server, phone as PWA (2026-11-13)

Alina wants Partgeist on her phone with camera upload and the same catalogue as the Mac.
Claude Code CLI only runs under her Mac login, so the Mac stays the single brain and the single
database; the phone is a thin client and there is nothing to sync. `crates/server` embeds an
axum server in the desktop app (and in `partgeist serve`): `POST /api/call/<command>` takes the
same camelCase JSON arguments as the Tauri command of that name and returns its result, so the
UI's `api.ts` only swaps the transport. Photos reach the Mac through `POST /api/photos`
(multipart) and are staged exactly like dropped files, i.e. deleted after the analysis.
Job events are an SSE stream at `/api/events`. Blueprints and staged photos are served from
`/files?path=` only when the path is inside the data dir's `images/` or `photos/`.

The server listens on `127.0.0.1:7433` by default and has no auth of its own: run
`tailscale serve --bg 7433` on the Mac and open `https://<mac>.<tailnet>.ts.net` on the phone.
Tailscale supplies HTTPS (needed for "Add to Home Screen" niceties) and limits access to
Alina's devices. `PARTGEIST_LISTEN=0.0.0.0:7433` exposes it on the LAN for anyone who prefers
that and accepts the risk. Rejected: native iOS build (needs this server anyway, plus signing),
cloud backend with the Claude API (changes the cost model, v1 non-goal), syncing the SQLite file
through iCloud (corruption-prone, still no Claude on the phone).
