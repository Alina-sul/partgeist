# Partgeist

A quiet macOS catalogue for the electronic, musical and technical bits you keep in drawers.
Photograph a part; Claude tells you what it is and what it is for, draws a blueprint of it, files
it in a category and notices when you already own one. The photo itself is never kept. Keep counts, notes, builds, and chat with
Claude about any part when you want to learn more. Works in English or Hebrew (right-to-left
layout, Claude writes in the chosen language).

Rust core · Tauri v2 · Svelte 5 · SQLite · Claude Code CLI (your subscription, no API key).

## Run it

Requirements: macOS 12+, Rust stable, Node 20+ with pnpm, and [Claude Code](https://claude.com/claude-code)
installed and logged in (`claude` on your PATH).

```sh
cd apps/desktop
pnpm install
pnpm tauri dev          # development
pnpm tauri build        # Partgeist.app under target/release/bundle/macos
pnpm tauri build --bundles dmg   # also a .dmg (needs Terminal → Finder automation permission)
```

No GUI needed to try the identification pipeline:

```sh
cargo run -q -p partgeist -- --data-dir /tmp/pg analyze path/to/photo.jpg
```

## How it saves tokens

- One structured call per part (`--json-schema`); one or more photos, each downscaled to 1024 px and sent inline
  as an image block: about 4.8k input tokens, ≈ $0.02 on Sonnet. One more text-only call draws
  the SVG blueprint (≈ $0.035), once per item.
- No tool schemas, MCP servers or Claude Code's default agent prompt in the call
  (`--tools ""`, `--strict-mcp-config`, `--system-prompt`).
- Explanations and chats happen only when you click; long explanations are cached forever.
- The "blueprint" image is drawn locally with edge detection, not by a model.
- Every call's cost is recorded; Settings shows the running total.

## Updating while jobs run

Claude runs as detached subprocesses with their output on disk. Quit, rebuild, relaunch: the
worker re-attaches to live processes and ingests anything that finished while the app was away.

## Releases

Push a tag like `v0.1.0` and the Release workflow builds `Partgeist.app` and attaches a zip to a
GitHub release. The bundle is unsigned: macOS will ask you to right-click → Open the first time.
Signing and the auto-updater need an Apple Developer certificate (`APPLE_CERTIFICATE`,
`APPLE_SIGNING_IDENTITY` secrets + `tauri-plugin-updater`), not set up yet.

See `docs/PLAN.md` for scope and architecture and `CLAUDE.md` for contributor rules.
