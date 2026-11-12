//! Full-text search. The FTS row for an item is rebuilt whenever the item or its notes change
//! (`reindex_item`), which keeps the index logic in one place instead of in triggers.

use rusqlite::params;

use super::Db;
use crate::config::SEARCH_LIMIT;
use crate::models::ItemSummary;
use crate::Result;

impl Db {
    pub(crate) fn reindex_item(&self, item_id: &str) -> Result<()> {
        let conn = self.conn();
        conn.execute("DELETE FROM items_fts WHERE item_id = ?1", [item_id])?;
        let notes: String = conn
            .prepare("SELECT body FROM notes WHERE item_id = ?1")?
            .query_map([item_id], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
            .join("\n");
        let identifiers: String = conn
            .query_row("SELECT identifiers FROM items WHERE id = ?1", [item_id], |r| r.get(0))
            .unwrap_or_default();
        let identifiers_text =
            serde_json::from_str::<Vec<String>>(&identifiers).unwrap_or_default().join(" ");
        conn.execute(
            "INSERT INTO items_fts(item_id, title, part_number, description, used_for, identifiers, notes)
             SELECT id, title, COALESCE(part_number,''), description, COALESCE(used_for,''), ?2, ?3 FROM items WHERE id = ?1",
            params![item_id, identifiers_text, notes],
        )?;
        Ok(())
    }

    /// Keyword search across title, part number, description, use, identifiers and notes.
    /// Every word is prefix-matched so "volt reg" finds "voltage regulator".
    pub fn search_items(&self, query: &str) -> Result<Vec<ItemSummary>> {
        let Some(fts_query) = build_fts_query(query) else {
            return Ok(Vec::new());
        };
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT i.id, i.category_id, i.title, i.part_number, i.count, i.primary_image_id,
                    snippet(items_fts, -1, '', '', '…', 18)
             FROM items_fts JOIN items i ON i.id = items_fts.item_id
             WHERE items_fts MATCH ?1
             ORDER BY bm25(items_fts, 0.0, 8.0, 6.0, 2.0, 3.0, 2.0, 1.5)
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_query, SEARCH_LIMIT as i64], super::items::row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// Turns free text into a safe FTS5 expression: quoted prefix terms joined by implicit AND.
pub(crate) fn build_fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .map(|w| w.chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == '.').collect::<String>())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{}\"*", w.replace('"', "")))
        .collect();
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}
