use rusqlite::{params, OptionalExtension, Row};

use super::{new_id, now, Db};
use crate::models::{Item, ItemDraft, ItemSummary};
use crate::{Error, Result};

const ITEM_COLS: &str = "id, category_id, title, part_number, description, used_for, identifiers,
    deep_dive, count, primary_image_id, created_at, updated_at";

fn row_to_item(r: &Row) -> rusqlite::Result<Item> {
    let identifiers: String = r.get(6)?;
    Ok(Item {
        id: r.get(0)?,
        category_id: r.get(1)?,
        title: r.get(2)?,
        part_number: r.get(3)?,
        description: r.get(4)?,
        used_for: r.get::<_, Option<String>>(5)?.filter(|s| !s.trim().is_empty()),
        identifiers: serde_json::from_str(&identifiers).unwrap_or_default(),
        deep_dive: r.get(7)?,
        count: r.get(8)?,
        primary_image_id: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

/// Trims and turns blank strings into NULL.
fn clean_optional(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

const SUMMARY_COLS: &str = "id, category_id, title, part_number, count, primary_image_id,
    substr(description, 1, 140)";

pub(super) fn row_to_summary(r: &Row) -> rusqlite::Result<ItemSummary> {
    Ok(ItemSummary {
        id: r.get(0)?,
        category_id: r.get(1)?,
        title: r.get(2)?,
        part_number: r.get(3)?,
        count: r.get(4)?,
        primary_image_id: r.get(5)?,
        excerpt: r.get(6)?,
    })
}

impl Db {
    pub fn get_item(&self, id: &str) -> Result<Item> {
        self.conn()
            .query_row(&format!("SELECT {ITEM_COLS} FROM items WHERE id = ?1"), [id], row_to_item)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("item {id}")))
    }

    pub fn insert_item(&self, draft: &ItemDraft, primary_image_id: Option<&str>) -> Result<Item> {
        let id = new_id();
        let ts = now();
        self.conn().execute(
            &format!("INSERT INTO items({ITEM_COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7,NULL,?8,?9,?10,?10)"),
            params![
                id,
                draft.category_id,
                draft.title.trim(),
                clean_optional(draft.part_number.as_deref()),
                draft.description.trim(),
                clean_optional(draft.used_for.as_deref()),
                serde_json::to_string(&draft.identifiers)?,
                draft.count.max(0),
                primary_image_id,
                ts,
            ],
        )?;
        self.reindex_item(&id)?;
        self.get_item(&id)
    }

    pub fn update_item(&self, id: &str, draft: &ItemDraft) -> Result<Item> {
        self.conn().execute(
            "UPDATE items SET category_id=?2, title=?3, part_number=?4, description=?5, used_for=?6,
                identifiers=?7, count=?8, updated_at=?9 WHERE id=?1",
            params![
                id,
                draft.category_id,
                draft.title.trim(),
                clean_optional(draft.part_number.as_deref()),
                draft.description.trim(),
                clean_optional(draft.used_for.as_deref()),
                serde_json::to_string(&draft.identifiers)?,
                draft.count.max(0),
                now(),
            ],
        )?;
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

    pub fn set_primary_image(&self, id: &str, image_id: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE items SET primary_image_id = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, image_id, now()],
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
            "SELECT {SUMMARY_COLS} FROM items WHERE category_id IN ({placeholders}) ORDER BY title"
        ))?;
        let rows = stmt.query_map(rusqlite::params_from_iter(category_ids), row_to_summary)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Compact catalogue listing for the dedup section of the analysis prompt.
    pub fn list_item_summaries(&self, limit: usize) -> Result<Vec<ItemSummary>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare(&format!("SELECT {SUMMARY_COLS} FROM items ORDER BY updated_at DESC LIMIT ?1"))?;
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
