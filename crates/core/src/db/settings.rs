use rusqlite::{params, OptionalExtension};

use super::Db;
use crate::config::settings_keys as k;
use crate::config::DEFAULT_MODEL;
use crate::models::{Language, Settings};
use crate::Result;

impl Db {
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn().execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn settings(&self) -> Result<Settings> {
        let get = |key: &str, default: &str| -> Result<String> {
            Ok(self.get_setting(key)?.unwrap_or_else(|| default.to_string()))
        };
        Ok(Settings {
            language: if get(k::LANGUAGE, "en")? == "he" { Language::He } else { Language::En },
            model_analyze: get(k::MODEL_ANALYZE, DEFAULT_MODEL)?,
            model_chat: get(k::MODEL_CHAT, DEFAULT_MODEL)?,
            chat_web_tools: get(k::CHAT_WEB_TOOLS, "false")? == "true",
            theme: get(k::THEME, "system")?,
            claude_bin: get(k::CLAUDE_BIN, "")?,
        })
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        self.set_setting(k::MODEL_ANALYZE, &s.model_analyze)?;
        self.set_setting(k::MODEL_CHAT, &s.model_chat)?;
        self.set_setting(k::CHAT_WEB_TOOLS, if s.chat_web_tools { "true" } else { "false" })?;
        self.set_setting(k::THEME, &s.theme)?;
        self.set_setting(k::CLAUDE_BIN, &s.claude_bin)?;
        self.set_setting(k::LANGUAGE, if s.language == Language::He { "he" } else { "en" })?;
        Ok(())
    }
}
