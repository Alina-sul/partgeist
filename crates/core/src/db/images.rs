use rusqlite::{params, OptionalExtension, Row};

use super::{now, Db};
use crate::models::ImageRecord;
use crate::{Error, Result};

const COLS: &str = "id, item_id, original_path, analysis_path, thumb_path, sketch_path, created_at";

fn row_to_image(r: &Row) -> rusqlite::Result<ImageRecord> {
    Ok(ImageRecord {
        id: r.get(0)?,
        item_id: r.get(1)?,
        original_path: r.get(2)?,
        analysis_path: r.get(3)?,
        thumb_path: r.get(4)?,
        sketch_path: r.get(5)?,
        created_at: r.get(6)?,
    })
}

impl Db {
    pub fn insert_image(&self, rec: &ImageRecord) -> Result<()> {
        self.conn().execute(
            &format!("INSERT INTO images({COLS}) VALUES (?1,?2,?3,?4,?5,?6,?7)"),
            params![
                rec.id,
                rec.item_id,
                rec.original_path,
                rec.analysis_path,
                rec.thumb_path,
                rec.sketch_path,
                now()
            ],
        )?;
        Ok(())
    }

    pub fn get_image(&self, id: &str) -> Result<ImageRecord> {
        self.conn()
            .query_row(&format!("SELECT {COLS} FROM images WHERE id = ?1"), [id], row_to_image)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("image {id}")))
    }

    pub fn attach_image(&self, image_id: &str, item_id: &str) -> Result<()> {
        self.conn().execute("UPDATE images SET item_id = ?2 WHERE id = ?1", params![image_id, item_id])?;
        Ok(())
    }

    pub fn list_item_images(&self, item_id: &str) -> Result<Vec<ImageRecord>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare(&format!("SELECT {COLS} FROM images WHERE item_id = ?1 ORDER BY created_at"))?;
        let rows = stmt.query_map([item_id], row_to_image)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn delete_image(&self, id: &str) -> Result<()> {
        self.conn().execute("DELETE FROM images WHERE id = ?1", [id])?;
        Ok(())
    }
}
