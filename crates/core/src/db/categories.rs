use rusqlite::{params, OptionalExtension, Row};

use super::{new_id, now, Db};
use crate::models::{Category, Crumb};
use crate::{Error, Result};

fn clean(name: Option<&str>) -> Option<String> {
    name.map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

fn row_to_category(r: &Row) -> rusqlite::Result<Category> {
    Ok(Category {
        id: r.get(0)?,
        parent_id: r.get(1)?,
        name: r.get(2)?,
        name_he: r.get(3)?,
        sort: r.get(4)?,
        item_count: r.get(5)?,
    })
}

const SELECT: &str = "SELECT c.id, c.parent_id, c.name, c.name_he, c.sort,
        (SELECT COUNT(*) FROM items i WHERE i.category_id = c.id)
     FROM categories c";

impl Db {
    pub fn list_categories(&self) -> Result<Vec<Category>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!("{SELECT} ORDER BY c.sort, c.name"))?;
        let rows = stmt.query_map([], row_to_category)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn get_category(&self, id: &str) -> Result<Category> {
        self.conn()
            .query_row(&format!("{SELECT} WHERE c.id = ?1"), [id], row_to_category)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("category {id}")))
    }

    pub fn insert_category(
        &self,
        parent_id: Option<&str>,
        name: &str,
        name_he: Option<&str>,
    ) -> Result<Category> {
        let id = new_id();
        self.conn().execute(
            "INSERT INTO categories(id, parent_id, name, name_he, sort, created_at) VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![id, parent_id, name.trim(), clean(name_he), now()],
        )?;
        self.get_category(&id)
    }

    pub fn set_category_name_he(&self, id: &str, name_he: &str) -> Result<()> {
        self.conn()
            .execute("UPDATE categories SET name_he = ?2 WHERE id = ?1", params![id, clean(Some(name_he))])?;
        Ok(())
    }

    /// Case-insensitive lookup of a child by name.
    pub fn find_child_category(&self, parent_id: Option<&str>, name: &str) -> Result<Option<Category>> {
        let sql = match parent_id {
            Some(_) => format!("{SELECT} WHERE c.parent_id = ?1 AND c.name = ?2 COLLATE NOCASE"),
            None => {
                format!("{SELECT} WHERE c.parent_id IS NULL AND ?1 IS NULL AND c.name = ?2 COLLATE NOCASE")
            }
        };
        Ok(self.conn().query_row(&sql, params![parent_id, name.trim()], row_to_category).optional()?)
    }

    /// Walk a path of names from the root, creating missing nodes. Returns the leaf.
    /// `path_he` (same length, or empty) names new nodes in Hebrew and fills in old ones
    /// that have no Hebrew name yet.
    pub fn ensure_category_path(&self, path: &[String], path_he: &[String]) -> Result<Category> {
        if path.is_empty() {
            return Err(Error::Invalid("empty category path".into()));
        }
        let mut parent: Option<Category> = None;
        for (i, name) in path.iter().enumerate() {
            let parent_id = parent.as_ref().map(|c| c.id.as_str());
            let he = path_he.get(i).map(String::as_str).filter(|h| !h.trim().is_empty());
            let node = match (self.find_child_category(parent_id, name)?, he) {
                (Some(c), Some(he)) if c.name_he.is_none() => {
                    self.set_category_name_he(&c.id, he)?;
                    self.get_category(&c.id)?
                }
                (Some(c), _) => c,
                (None, he) => self.insert_category(parent_id, name, he)?,
            };
            parent = Some(node);
        }
        Ok(parent.expect("non-empty path"))
    }

    /// Root → leaf trail for breadcrumbs.
    pub fn category_trail(&self, id: &str) -> Result<Vec<Crumb>> {
        let mut trail = Vec::new();
        let mut cursor = Some(id.to_string());
        while let Some(cid) = cursor {
            let c = self.get_category(&cid)?;
            cursor = c.parent_id.clone();
            trail.push(Crumb { id: c.id, name: c.name });
        }
        trail.reverse();
        Ok(trail)
    }

    /// The category and every descendant, for "show all items under X".
    pub fn category_subtree_ids(&self, id: &str) -> Result<Vec<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "WITH RECURSIVE sub(id) AS (
                SELECT id FROM categories WHERE id = ?1
                UNION ALL
                SELECT c.id FROM categories c JOIN sub ON c.parent_id = sub.id
             ) SELECT id FROM sub",
        )?;
        let rows = stmt.query_map([id], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn rename_category(&self, id: &str, name: &str) -> Result<()> {
        self.conn().execute("UPDATE categories SET name = ?2 WHERE id = ?1", params![id, name.trim()])?;
        Ok(())
    }

    /// Deletes an empty leaf category. Refuses if it has items or children.
    pub fn delete_category(&self, id: &str) -> Result<()> {
        let conn = self.conn();
        let in_use: i64 = conn.query_row(
            "SELECT (SELECT COUNT(*) FROM items WHERE category_id = ?1)
                  + (SELECT COUNT(*) FROM categories WHERE parent_id = ?1)",
            [id],
            |r| r.get(0),
        )?;
        if in_use > 0 {
            return Err(Error::Invalid("category is not empty".into()));
        }
        conn.execute("DELETE FROM categories WHERE id = ?1", [id])?;
        Ok(())
    }
}
