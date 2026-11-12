use rusqlite::{params, OptionalExtension, Row};

use super::items::row_to_summary;
use super::translations::CURRENT_LANG;
use super::{new_id, now, Db};
use crate::models::{Build, BuildItem, BuildStatus};
use crate::{Error, Result};

const SELECT: &str = "SELECT b.id, b.name, b.description, b.created_at,
        (SELECT COUNT(*) FROM build_items bi WHERE bi.build_id = b.id), b.status
     FROM builds b";

fn row_to_build(r: &Row) -> rusqlite::Result<Build> {
    let status: String = r.get(5)?;
    Ok(Build {
        id: r.get(0)?,
        name: r.get(1)?,
        description: r.get(2)?,
        created_at: r.get(3)?,
        item_count: r.get(4)?,
        status: if status == "built" { BuildStatus::Built } else { BuildStatus::Planned },
    })
}

impl Db {
    pub fn list_builds(&self) -> Result<Vec<Build>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!("{SELECT} ORDER BY b.created_at DESC"))?;
        let rows = stmt.query_map([], row_to_build)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn get_build(&self, id: &str) -> Result<Build> {
        self.conn()
            .query_row(&format!("{SELECT} WHERE b.id = ?1"), [id], row_to_build)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("build {id}")))
    }

    pub fn insert_build(&self, name: &str, description: &str) -> Result<Build> {
        let id = new_id();
        self.conn().execute(
            "INSERT INTO builds(id, name, description, created_at) VALUES (?1,?2,?3,?4)",
            params![id, name.trim(), description.trim(), now()],
        )?;
        self.get_build(&id)
    }

    pub fn update_build(&self, id: &str, name: &str, description: &str) -> Result<Build> {
        self.conn().execute(
            "UPDATE builds SET name = ?2, description = ?3 WHERE id = ?1",
            params![id, name.trim(), description.trim()],
        )?;
        self.get_build(id)
    }

    pub fn delete_build(&self, id: &str) -> Result<()> {
        self.conn().execute("DELETE FROM builds WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Flips a build between planned and built, moving its parts out of (or back into) stock.
    /// Counts never go below zero, so a build can be marked built even if stock was short.
    pub fn set_build_status(&self, id: &str, status: BuildStatus) -> Result<Build> {
        let current = self.get_build(id)?;
        if current.status == status {
            return Ok(current);
        }
        let sign = if status == BuildStatus::Built { -1 } else { 1 };
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE items SET count = MAX(0, count + ?2 * (SELECT quantity FROM build_items
                 WHERE build_id = ?1 AND item_id = items.id)), updated_at = ?3
             WHERE id IN (SELECT item_id FROM build_items WHERE build_id = ?1)",
            params![id, sign, now()],
        )?;
        let status_str = if status == BuildStatus::Built { "built" } else { "planned" };
        tx.execute("UPDATE builds SET status = ?2 WHERE id = ?1", params![id, status_str])?;
        tx.commit()?;
        drop(conn);
        self.get_build(id)
    }

    /// Sets the quantity of an item in a build; zero removes it.
    pub fn set_build_item(&self, build_id: &str, item_id: &str, quantity: i64) -> Result<()> {
        let conn = self.conn();
        if quantity <= 0 {
            conn.execute(
                "DELETE FROM build_items WHERE build_id = ?1 AND item_id = ?2",
                params![build_id, item_id],
            )?;
        } else {
            conn.execute(
                "INSERT INTO build_items(build_id, item_id, quantity) VALUES (?1,?2,?3)
                 ON CONFLICT(build_id, item_id) DO UPDATE SET quantity = excluded.quantity",
                params![build_id, item_id, quantity],
            )?;
        }
        Ok(())
    }

    pub fn list_build_items(&self, build_id: &str) -> Result<Vec<BuildItem>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT i.id, i.category_id, COALESCE(t.title, i.title), i.part_number, i.count, i.sketch_path,
                        i.color, substr(COALESCE(t.description, i.description), 1, 140), bi.quantity
                 FROM build_items bi JOIN items i ON i.id = bi.item_id
                 LEFT JOIN item_translations t ON t.item_id = i.id AND t.lang = {CURRENT_LANG}
                 WHERE bi.build_id = ?1 ORDER BY 3"
        ))?;
        let rows = stmt.query_map([build_id], |r| {
            Ok(BuildItem { build_id: build_id.to_string(), item: row_to_summary(r)?, quantity: r.get(8)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Builds that use a given item, with quantity.
    pub fn builds_using_item(&self, item_id: &str) -> Result<Vec<(Build, i64)>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "{SELECT} JOIN build_items bi ON bi.build_id = b.id WHERE bi.item_id = ?1 ORDER BY b.name"
        ))?;
        let rows = stmt.query_map([item_id], |r| Ok((row_to_build(r)?, 0i64)))?;
        let mut out: Vec<(Build, i64)> = rows.collect::<rusqlite::Result<_>>()?;
        for (build, qty) in &mut out {
            *qty = conn.query_row(
                "SELECT quantity FROM build_items WHERE build_id = ?1 AND item_id = ?2",
                params![build.id, item_id],
                |r| r.get(0),
            )?;
        }
        Ok(out)
    }
}
