PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);

CREATE TABLE IF NOT EXISTS categories (
    id         TEXT PRIMARY KEY,
    parent_id  TEXT REFERENCES categories(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    name_he    TEXT,
    sort       INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    UNIQUE (parent_id, name)
);

CREATE TABLE IF NOT EXISTS items (
    id               TEXT PRIMARY KEY,
    category_id      TEXT NOT NULL REFERENCES categories(id),
    title            TEXT NOT NULL,
    part_number      TEXT,
    description      TEXT NOT NULL DEFAULT '',
    used_for         TEXT,
    deep_dive        TEXT,
    count            INTEGER NOT NULL DEFAULT 1,
    sketch_path      TEXT,
    color            TEXT,
    language         TEXT NOT NULL DEFAULT 'en',
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS items_category ON items(category_id);

-- Cached translations of an item's text, one row per language; cleared when the item is edited.
CREATE TABLE IF NOT EXISTS item_translations (
    item_id     TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    lang        TEXT NOT NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL,
    used_for    TEXT,
    created_at  TEXT NOT NULL,
    PRIMARY KEY (item_id, lang)
);

CREATE TABLE IF NOT EXISTS notes (
    id         TEXT PRIMARY KEY,
    item_id    TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    body       TEXT NOT NULL,
    source     TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS notes_item ON notes(item_id);

CREATE TABLE IF NOT EXISTS chat_sessions (
    item_id           TEXT PRIMARY KEY REFERENCES items(id) ON DELETE CASCADE,
    claude_session_id TEXT NOT NULL,
    model             TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS chat_messages (
    id         TEXT PRIMARY KEY,
    item_id    TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    role       TEXT NOT NULL,
    body       TEXT NOT NULL,
    cost_usd   REAL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS chat_messages_item ON chat_messages(item_id, created_at);

CREATE TABLE IF NOT EXISTS builds (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'planned',
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS build_items (
    build_id TEXT NOT NULL REFERENCES builds(id) ON DELETE CASCADE,
    item_id  TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (build_id, item_id)
);

CREATE TABLE IF NOT EXISTS jobs (
    id            TEXT PRIMARY KEY,
    kind          TEXT NOT NULL,
    status        TEXT NOT NULL,
    item_id       TEXT,
    photo_path    TEXT,
    input         TEXT NOT NULL,
    output        TEXT,
    error         TEXT,
    pid           INTEGER,
    cost_usd      REAL,
    input_tokens  INTEGER,
    output_tokens INTEGER,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS jobs_status ON jobs(status);

CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- Contentless-ish FTS index maintained by the repository layer (see search.rs).
CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
    item_id UNINDEXED,
    title,
    part_number,
    description,
    used_for,
    notes,
    tokenize = 'porter unicode61'
);
