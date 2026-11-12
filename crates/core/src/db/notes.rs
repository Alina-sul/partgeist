use rusqlite::{params, Row};

use super::{new_id, now, Db};
use crate::models::{Note, NoteSource};
use crate::Result;

fn row_to_note(r: &Row) -> rusqlite::Result<Note> {
    let source: String = r.get(3)?;
    Ok(Note {
        id: r.get(0)?,
        item_id: r.get(1)?,
        body: r.get(2)?,
        source: if source == "chat" { NoteSource::Chat } else { NoteSource::User },
        created_at: r.get(4)?,
    })
}

impl Db {
    pub fn list_notes(&self, item_id: &str) -> Result<Vec<Note>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, item_id, body, source, created_at FROM notes WHERE item_id = ?1 ORDER BY created_at",
        )?;
        let rows = stmt.query_map([item_id], row_to_note)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_note(&self, item_id: &str, body: &str, source: NoteSource) -> Result<Note> {
        let id = new_id();
        let ts = now();
        let src = match source {
            NoteSource::User => "user",
            NoteSource::Chat => "chat",
        };
        self.conn().execute(
            "INSERT INTO notes(id, item_id, body, source, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![id, item_id, body.trim(), src, ts],
        )?;
        self.reindex_item(item_id)?;
        Ok(Note { id, item_id: item_id.into(), body: body.trim().into(), source, created_at: ts })
    }

    pub fn update_note(&self, id: &str, body: &str) -> Result<()> {
        let item_id: String = {
            let conn = self.conn();
            conn.execute("UPDATE notes SET body = ?2 WHERE id = ?1", params![id, body.trim()])?;
            conn.query_row("SELECT item_id FROM notes WHERE id = ?1", [id], |r| r.get(0))?
        };
        self.reindex_item(&item_id)
    }

    pub fn delete_note(&self, id: &str) -> Result<()> {
        let item_id: Option<String> = {
            let conn = self.conn();
            let item_id = conn.query_row("SELECT item_id FROM notes WHERE id = ?1", [id], |r| r.get(0)).ok();
            conn.execute("DELETE FROM notes WHERE id = ?1", [id])?;
            item_id
        };
        if let Some(item_id) = item_id {
            self.reindex_item(&item_id)?;
        }
        Ok(())
    }
}
