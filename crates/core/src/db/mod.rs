//! SQLite access. One connection behind a mutex is plenty for a single-user desktop app and
//! keeps writes serialised. Each submodule adds methods for one table family.

mod builds;
mod categories;
mod chats;
mod items;
pub(crate) mod jobs;
mod notes;
mod search;
mod settings;
mod translations;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::Result;

const SCHEMA: &str = include_str!("schema.sql");

/// Incremental migrations for databases created by older versions. `schema.sql` always
/// describes the current shape (for fresh databases); each entry here upgrades one version.
const MIGRATIONS: &[(i64, &str)] = &[
    (2, "ALTER TABLE builds ADD COLUMN status TEXT NOT NULL DEFAULT 'planned'"),
    // Photos are no longer stored and identifiers are gone; the blueprint is an SVG per item.
    (
        3,
        "ALTER TABLE items ADD COLUMN sketch_path TEXT;
         ALTER TABLE items DROP COLUMN identifiers;
         ALTER TABLE items DROP COLUMN primary_image_id;
         DROP TABLE IF EXISTS images;
         ALTER TABLE jobs RENAME COLUMN image_id TO photo_path;
         DROP TABLE IF EXISTS items_fts;
         CREATE VIRTUAL TABLE items_fts USING fts5(item_id UNINDEXED, title, part_number, description,
             used_for, notes, tokenize = 'porter unicode61');
         INSERT INTO items_fts(item_id, title, part_number, description, used_for, notes)
             SELECT id, title, COALESCE(part_number, ''), description, COALESCE(used_for, ''),
                    COALESCE((SELECT group_concat(body, char(10)) FROM notes WHERE notes.item_id = items.id), '')
             FROM items;",
    ),
    (4, "ALTER TABLE items ADD COLUMN color TEXT"),
    // Categories are no longer seeded; drop the predefined ones that never got an item.
    (
        5,
        "DELETE FROM categories WHERE id NOT IN (SELECT category_id FROM items)
            AND id NOT IN (SELECT parent_id FROM categories WHERE parent_id IS NOT NULL
                           AND id IN (SELECT category_id FROM items));",
    ),
    (
        6,
        "ALTER TABLE items ADD COLUMN language TEXT NOT NULL DEFAULT 'en';
         CREATE TABLE IF NOT EXISTS item_translations (
             item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE, lang TEXT NOT NULL,
             title TEXT NOT NULL, description TEXT NOT NULL, used_for TEXT, created_at TEXT NOT NULL,
             PRIMARY KEY (item_id, lang));",
    ),
    // Claude proposes a Hebrew name with every category path; the English name stays the key.
    (7, "ALTER TABLE categories ADD COLUMN name_he TEXT"),
];
const SCHEMA_VERSION: i64 = 7;

pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        let db = Self { conn: Mutex::new(Connection::open_in_memory()?) };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.conn();
        let fresh: bool =
            conn.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name = 'schema_version'", [], |r| {
                r.get::<_, i64>(0)
            })? == 0;
        conn.execute_batch(SCHEMA)?;
        if fresh {
            conn.execute("INSERT INTO schema_version(version) VALUES (?1)", [SCHEMA_VERSION])?;
            return Ok(());
        }
        let mut version: i64 = conn.query_row("SELECT version FROM schema_version", [], |r| r.get(0))?;
        for (target, sql) in MIGRATIONS {
            if version < *target {
                conn.execute_batch(sql)?;
                conn.execute("UPDATE schema_version SET version = ?1", [target])?;
                version = *target;
            }
        }
        Ok(())
    }

    pub(crate) fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub(crate) fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
