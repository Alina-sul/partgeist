use rusqlite::{params, OptionalExtension, Row};

use super::{new_id, now, Db};
use crate::models::{ChatMessage, ChatRole};
use crate::Result;

fn row_to_message(r: &Row) -> rusqlite::Result<ChatMessage> {
    let role: String = r.get(2)?;
    Ok(ChatMessage {
        id: r.get(0)?,
        item_id: r.get(1)?,
        role: if role == "user" { ChatRole::User } else { ChatRole::Assistant },
        body: r.get(3)?,
        cost_usd: r.get(4)?,
        created_at: r.get(5)?,
    })
}

impl Db {
    pub fn list_chat(&self, item_id: &str) -> Result<Vec<ChatMessage>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, item_id, role, body, cost_usd, created_at FROM chat_messages
             WHERE item_id = ?1 ORDER BY created_at",
        )?;
        let rows = stmt.query_map([item_id], row_to_message)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_chat_message(
        &self,
        item_id: &str,
        role: ChatRole,
        body: &str,
        cost_usd: Option<f64>,
    ) -> Result<ChatMessage> {
        let id = new_id();
        let ts = now();
        let role_str = match role {
            ChatRole::User => "user",
            ChatRole::Assistant => "assistant",
        };
        self.conn().execute(
            "INSERT INTO chat_messages(id, item_id, role, body, cost_usd, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
            params![id, item_id, role_str, body, cost_usd, ts],
        )?;
        Ok(ChatMessage { id, item_id: item_id.into(), role, body: body.into(), cost_usd, created_at: ts })
    }

    /// Claude session id for an item's chat, if a conversation has started.
    pub fn chat_session(&self, item_id: &str) -> Result<Option<String>> {
        Ok(self
            .conn()
            .query_row("SELECT claude_session_id FROM chat_sessions WHERE item_id = ?1", [item_id], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn set_chat_session(&self, item_id: &str, session_id: &str, model: &str) -> Result<()> {
        self.conn().execute(
            "INSERT INTO chat_sessions(item_id, claude_session_id, model, updated_at) VALUES (?1,?2,?3,?4)
             ON CONFLICT(item_id) DO UPDATE SET claude_session_id = excluded.claude_session_id,
                 model = excluded.model, updated_at = excluded.updated_at",
            params![item_id, session_id, model, now()],
        )?;
        Ok(())
    }

    /// Forget the conversation (messages and the Claude session). Next message starts fresh.
    pub fn clear_chat(&self, item_id: &str) -> Result<()> {
        let conn = self.conn();
        conn.execute("DELETE FROM chat_messages WHERE item_id = ?1", [item_id])?;
        conn.execute("DELETE FROM chat_sessions WHERE item_id = ?1", [item_id])?;
        Ok(())
    }
}
