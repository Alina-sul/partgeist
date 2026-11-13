use rusqlite::{params, OptionalExtension};

use super::{now, Db};
use crate::models::{ItemText, Language};
use crate::Result;

/// SQL fragment: the language the UI is currently set to.
pub(super) const CURRENT_LANG: &str =
    "(SELECT COALESCE(MAX(value), 'en') FROM settings WHERE key = 'language')";

impl Db {
    pub fn set_translation(&self, item_id: &str, lang: Language, text: &ItemText) -> Result<()> {
        self.conn().execute(
            "INSERT INTO item_translations(item_id, lang, title, description, used_for, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(item_id, lang) DO UPDATE SET title = excluded.title,
                 description = excluded.description, used_for = excluded.used_for, created_at = excluded.created_at",
            params![item_id, lang.code(), text.title.trim(), text.description.trim(), text.used_for, now()],
        )?;
        Ok(())
    }

    pub fn has_translation(&self, item_id: &str, lang: Language) -> Result<bool> {
        Ok(self
            .conn()
            .query_row(
                "SELECT 1 FROM item_translations WHERE item_id = ?1 AND lang = ?2",
                params![item_id, lang.code()],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Items written in another language that have no cached translation into `lang`.
    pub fn items_missing_translation(&self, lang: Language) -> Result<Vec<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT i.id FROM items i WHERE i.language != ?1
               AND NOT EXISTS (SELECT 1 FROM item_translations t WHERE t.item_id = i.id AND t.lang = ?1)
             ORDER BY i.updated_at DESC",
        )?;
        let rows = stmt.query_map([lang.code()], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn clear_translations(&self, item_id: &str) -> Result<()> {
        self.conn().execute("DELETE FROM item_translations WHERE item_id = ?1", [item_id])?;
        Ok(())
    }
}
