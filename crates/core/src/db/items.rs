use rusqlite::{params, OptionalExtension, Row};

use super::translations::CURRENT_LANG;
use super::{new_id, now, Db};
use crate::color::normalise_hex;
use crate::models::{Item, ItemDraft, ItemSummary, ItemText, Language};
use crate::{Error, Result};

const ITEM_COLS: &str = "id, category_id, title, part_number, description, used_for,
    deep_dive, count, sketch_path, color, created_at, updated_at, language";

/// Item plus its translation into the current UI language, if one is cached.
fn item_select() -> String {
    let cols = ITEM_COLS.split(',').map(|c| format!("i.{}", c.trim())).collect::<Vec<_>>().join(", ");
    format!(
        "SELECT {cols}, t.title, t.description, t.used_for FROM items i
         LEFT JOIN item_translations t ON t.item_id = i.id AND t.lang = {CURRENT_LANG}"
    )
}

fn row_to_item(r: &Row) -> rusqlite::Result<Item> {
    let language: String = r.get(12)?;
    let translated_title: Option<String> = r.get(13)?;
    Ok(Item {
        id: r.get(0)?,
        category_id: r.get(1)?,
        title: r.get(2)?,
        part_number: r.get(3)?,
        description: r.get(4)?,
        used_for: r.get::<_, Option<String>>(5)?.filter(|s| !s.trim().is_empty()),
        deep_dive: r.get(6)?,
        count: r.get(7)?,
        sketch_path: r.get(8)?,
        color: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        language: Language::parse(&language),
        display: match translated_title {
            Some(title) => Some(ItemText { title, description: r.get(14)?, used_for: r.get(15)? }),
            None => None,
        },
    })
}

/// Trims and turns blank strings into NULL.
fn clean_optional(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

/// Summary rows show the translated title/excerpt when one is cached for the current language.
const SUMMARY_SELECT: &str = "SELECT i.id, i.category_id, COALESCE(t.title, i.title), i.part_number, i.count,
    i.sketch_path, i.color, substr(COALESCE(t.description, i.description), 1, 140)
    FROM items i LEFT JOIN item_translations t ON t.item_id = i.id AND t.lang = ";

pub(super) fn row_to_summary(r: &Row) -> rusqlite::Result<ItemSummary> {
    Ok(ItemSummary {
        id: r.get(0)?,
        category_id: r.get(1)?,
        title: r.get(2)?,
        part_number: r.get(3)?,
        count: r.get(4)?,
        sketch_path: r.get(5)?,
        color: r.get(6)?,
        excerpt: r.get(7)?,
    })
}

impl Db {
    pub fn get_item(&self, id: &str) -> Result<Item> {
        self.conn()
            .query_row(&format!("{} WHERE i.id = ?1", item_select()), [id], row_to_item)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("item {id}")))
    }

    /// New items are written in the current UI language (Claude was told to write in it).
    pub fn insert_item(&self, draft: &ItemDraft) -> Result<Item> {
        let id = new_id();
        let ts = now();
        let language = self.settings()?.language;
        self.conn().execute(
            &format!("INSERT INTO items({ITEM_COLS}) VALUES (?1,?2,?3,?4,?5,?6,NULL,?7,NULL,?8,?9,?9,?10)"),
            params![
                id,
                draft.category_id,
                draft.title.trim(),
                clean_optional(draft.part_number.as_deref()),
                draft.description.trim(),
                clean_optional(draft.used_for.as_deref()),
                draft.count.max(0),
                draft.color.as_deref().and_then(normalise_hex),
                ts,
                language.code(),
            ],
        )?;
        self.reindex_item(&id)?;
        self.get_item(&id)
    }

    pub fn update_item(&self, id: &str, draft: &ItemDraft) -> Result<Item> {
        self.conn().execute(
            "UPDATE items SET category_id=?2, title=?3, part_number=?4, description=?5, used_for=?6,
                count=?7, color=?8, updated_at=?9 WHERE id=?1",
            params![
                id,
                draft.category_id,
                draft.title.trim(),
                clean_optional(draft.part_number.as_deref()),
                draft.description.trim(),
                clean_optional(draft.used_for.as_deref()),
                draft.count.max(0),
                draft.color.as_deref().and_then(normalise_hex),
                now(),
            ],
        )?;
        self.clear_translations(id)?;
        self.reindex_item(id)?;
        self.get_item(id)
    }

    /// Adds `delta` (may be negative); count never goes below zero.
    pub fn adjust_count(&self, id: &str, delta: i64) -> Result<Item> {
        self.conn().execute(
            "UPDATE items SET count = MAX(0, count + ?2), updated_at = ?3 WHERE id = ?1",
            params![id, delta, now()],
        )?;
        self.get_item(id)
    }

    pub fn set_deep_dive(&self, id: &str, text: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE items SET deep_dive = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, text, now()],
        )?;
        Ok(())
    }

    /// Replaces the source text (e.g. after a beginner-style rewrite); cached translations go stale, so they are dropped.
    pub fn set_item_text(&self, id: &str, text: &ItemText) -> Result<()> {
        self.conn().execute(
            "UPDATE items SET title = ?2, description = ?3, used_for = ?4, updated_at = ?5 WHERE id = ?1",
            params![id, text.title, text.description, text.used_for, now()],
        )?;
        self.clear_translations(id)?;
        self.reindex_item(id)
    }

    pub fn set_sketch_path(&self, id: &str, path: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE items SET sketch_path = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, path, now()],
        )?;
        Ok(())
    }

    pub fn delete_item(&self, id: &str) -> Result<()> {
        let conn = self.conn();
        conn.execute("DELETE FROM items_fts WHERE item_id = ?1", [id])?;
        conn.execute("DELETE FROM items WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Items in the category and all its sub-categories, newest first.
    pub fn list_items_in_categories(&self, category_ids: &[String]) -> Result<Vec<ItemSummary>> {
        if category_ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = std::iter::repeat_n("?", category_ids.len()).collect::<Vec<_>>().join(",");
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "{SUMMARY_SELECT}{CURRENT_LANG} WHERE i.category_id IN ({placeholders}) ORDER BY 3"
        ))?;
        let rows = stmt.query_map(rusqlite::params_from_iter(category_ids), row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Compact catalogue listing for the dedup section of the analysis prompt.
    pub fn list_item_summaries(&self, limit: usize) -> Result<Vec<ItemSummary>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare(&format!("{SUMMARY_SELECT}{CURRENT_LANG} ORDER BY i.updated_at DESC LIMIT ?1"))?;
        let rows = stmt.query_map([limit as i64], row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn recent_items(&self, limit: usize) -> Result<Vec<ItemSummary>> {
        self.list_item_summaries(limit)
    }

    pub fn item_count(&self) -> Result<i64> {
        Ok(self.conn().query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))?)
    }
}
