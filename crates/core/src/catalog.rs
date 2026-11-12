//! Service façade. The UI layers call only this; it composes the database, image pipeline and
//! job queue and holds the few rules that span them (e.g. what happens when an analysis is
//! accepted).

use std::path::Path;
use std::sync::Arc;

use crate::db::Db;
use crate::export;
use crate::images;
use crate::jobs::{AnalyzeInput, AskInput, ChatInput, DeepDiveInput, Listeners, Worker};
use crate::models::*;
use crate::paths::Paths;
use crate::{seed, Error, Result};

pub struct Partgeist {
    db: Arc<Db>,
    paths: Paths,
}

impl Partgeist {
    /// Opens (or creates) the catalogue at `paths` and starts the job worker.
    pub fn open(paths: Paths, listeners: Listeners) -> Result<Self> {
        let db = Arc::new(Db::open(&paths.db_file())?);
        seed::seed_if_empty(&db)?;
        Worker::start(Arc::clone(&db), paths.clone(), listeners);
        Ok(Self { db, paths })
    }

    /// Database only, no worker: for tests and read-only tooling.
    pub fn open_without_worker(paths: Paths) -> Result<Self> {
        let db = Arc::new(Db::open(&paths.db_file())?);
        seed::seed_if_empty(&db)?;
        Ok(Self { db, paths })
    }

    pub fn db(&self) -> &Db {
        &self.db
    }
    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    // ----- categories -------------------------------------------------------------------

    pub fn categories(&self) -> Result<Vec<Category>> {
        self.db.list_categories()
    }
    pub fn category_trail(&self, id: &str) -> Result<Vec<Crumb>> {
        self.db.category_trail(id)
    }
    pub fn create_category(&self, parent_id: Option<&str>, name: &str) -> Result<Category> {
        if name.trim().is_empty() {
            return Err(Error::Invalid("category name is empty".into()));
        }
        self.db.insert_category(parent_id, name)
    }
    pub fn rename_category(&self, id: &str, name: &str) -> Result<()> {
        self.db.rename_category(id, name)
    }
    pub fn delete_category(&self, id: &str) -> Result<()> {
        self.db.delete_category(id)
    }

    // ----- items --------------------------------------------------------------------------

    pub fn item(&self, id: &str) -> Result<Item> {
        self.db.get_item(id)
    }
    /// Items in a category including its sub-categories.
    pub fn items_in_category(&self, category_id: &str) -> Result<Vec<ItemSummary>> {
        let ids = self.db.category_subtree_ids(category_id)?;
        self.db.list_items_in_categories(&ids)
    }
    pub fn recent_items(&self, limit: usize) -> Result<Vec<ItemSummary>> {
        self.db.recent_items(limit)
    }
    pub fn search(&self, query: &str) -> Result<Vec<ItemSummary>> {
        self.db.search_items(query)
    }
    pub fn update_item(&self, id: &str, draft: &ItemDraft) -> Result<Item> {
        self.db.update_item(id, draft)
    }
    pub fn adjust_count(&self, id: &str, delta: i64) -> Result<Item> {
        self.db.adjust_count(id, delta)
    }
    pub fn delete_item(&self, id: &str) -> Result<()> {
        for img in self.db.list_item_images(id)? {
            let _ = std::fs::remove_dir_all(self.paths.image_dir(&img.id));
            self.db.delete_image(&img.id)?;
        }
        self.db.delete_item(id)
    }
    pub fn item_images(&self, item_id: &str) -> Result<Vec<ImageRecord>> {
        self.db.list_item_images(item_id)
    }
    pub fn set_primary_image(&self, item_id: &str, image_id: &str) -> Result<()> {
        self.db.set_primary_image(item_id, image_id)
    }
    pub fn image(&self, id: &str) -> Result<ImageRecord> {
        self.db.get_image(id)
    }
    pub fn builds_using_item(&self, item_id: &str) -> Result<Vec<(Build, i64)>> {
        self.db.builds_using_item(item_id)
    }

    // ----- photos & identification -------------------------------------------------------

    /// Adds another photo straight to an existing item (no identification).
    pub fn add_item_photo(&self, item_id: &str, source: &Path) -> Result<ImageRecord> {
        let item = self.db.get_item(item_id)?;
        let image = self.import_photo(source)?;
        self.db.attach_image(&image.id, item_id)?;
        if item.primary_image_id.is_none() {
            self.db.set_primary_image(item_id, &image.id)?;
        }
        self.db.get_image(&image.id)
    }

    /// Copies a photo into the store, derives thumb/analysis/sketch, records it (unattached).
    pub fn import_photo(&self, source: &Path) -> Result<ImageRecord> {
        let imported = images::import_photo(&self.paths, source)?;
        let rec = ImageRecord {
            id: imported.id,
            item_id: None,
            original_path: imported.original.to_string_lossy().into_owned(),
            analysis_path: imported.analysis.to_string_lossy().into_owned(),
            thumb_path: imported.thumb.to_string_lossy().into_owned(),
            sketch_path: imported.sketch.to_string_lossy().into_owned(),
            created_at: String::new(),
        };
        self.db.insert_image(&rec)?;
        self.db.get_image(&rec.id)
    }

    /// Queues identification of an imported photo. Returns the job to watch.
    pub fn start_analysis(&self, image_id: &str) -> Result<Job> {
        self.db.get_image(image_id)?;
        let model = self.db.settings()?.model_analyze;
        let input = serde_json::to_value(AnalyzeInput { image_id: image_id.into(), model })?;
        self.db.insert_job(JobKind::Analyze, None, Some(image_id), &input)
    }

    /// Applies the user's decision on a finished analysis. Returns the affected item, if any.
    pub fn resolve_analysis(&self, job_id: &str, decision: AnalysisDecision) -> Result<Option<Item>> {
        let job = self.db.get_job(job_id)?;
        let image_id =
            job.image_id.clone().ok_or_else(|| Error::Invalid("analysis job has no image".into()))?;
        match decision {
            AnalysisDecision::Create { draft } => {
                let item = self.db.insert_item(&draft, Some(&image_id))?;
                self.db.attach_image(&image_id, &item.id)?;
                Ok(Some(item))
            }
            AnalysisDecision::Merge { item_id, quantity } => {
                let item = self.db.adjust_count(&item_id, quantity.max(0))?;
                self.db.attach_image(&image_id, &item.id)?;
                if item.primary_image_id.is_none() {
                    self.db.set_primary_image(&item.id, &image_id)?;
                }
                Ok(Some(self.db.get_item(&item.id)?))
            }
            AnalysisDecision::Discard => {
                let _ = std::fs::remove_dir_all(self.paths.image_dir(&image_id));
                self.db.delete_image(&image_id)?;
                Ok(None)
            }
        }
    }

    /// Resolves a proposal's category path to a category id, creating missing leaves.
    pub fn category_for_path(&self, path: &[String]) -> Result<Category> {
        match self.db.ensure_category_path(path) {
            Ok(c) => Ok(c),
            Err(_) => self.db.ensure_category_path(&["Other".to_string()]),
        }
    }

    // ----- notes --------------------------------------------------------------------------

    pub fn notes(&self, item_id: &str) -> Result<Vec<Note>> {
        self.db.list_notes(item_id)
    }
    pub fn add_note(&self, item_id: &str, body: &str, source: NoteSource) -> Result<Note> {
        if body.trim().is_empty() {
            return Err(Error::Invalid("note is empty".into()));
        }
        self.db.add_note(item_id, body, source)
    }
    pub fn update_note(&self, id: &str, body: &str) -> Result<()> {
        self.db.update_note(id, body)
    }
    pub fn delete_note(&self, id: &str) -> Result<()> {
        self.db.delete_note(id)
    }

    // ----- chat & deep dive ----------------------------------------------------------------

    pub fn chat_messages(&self, item_id: &str) -> Result<Vec<ChatMessage>> {
        self.db.list_chat(item_id)
    }

    /// Stores the user's message and queues Claude's reply.
    pub fn send_chat(&self, item_id: &str, text: &str) -> Result<Job> {
        if text.trim().is_empty() {
            return Err(Error::Invalid("message is empty".into()));
        }
        self.db.get_item(item_id)?;
        self.db.add_chat_message(item_id, ChatRole::User, text.trim(), None)?;
        let settings = self.db.settings()?;
        let input = serde_json::to_value(ChatInput {
            item_id: item_id.into(),
            text: text.trim().into(),
            model: settings.model_chat,
            web_tools: settings.chat_web_tools,
        })?;
        self.db.insert_job(JobKind::Chat, Some(item_id), None, &input)
    }

    pub fn clear_chat(&self, item_id: &str) -> Result<()> {
        self.db.clear_chat(item_id)
    }

    /// "What do I have that can…": one structured call over the compact catalogue listing.
    pub fn ask_catalogue(&self, question: &str) -> Result<Job> {
        if question.trim().is_empty() {
            return Err(Error::Invalid("question is empty".into()));
        }
        let model = self.db.settings()?.model_chat;
        let input = serde_json::to_value(AskInput { question: question.trim().into(), model })?;
        self.db.insert_job(JobKind::Ask, None, None, &input)
    }

    /// Queues the long explanation. Callers should check `item.deep_dive` first; it is cached.
    pub fn request_deep_dive(&self, item_id: &str) -> Result<Job> {
        self.db.get_item(item_id)?;
        let model = self.db.settings()?.model_chat;
        let input = serde_json::to_value(DeepDiveInput { item_id: item_id.into(), model })?;
        self.db.insert_job(JobKind::DeepDive, Some(item_id), None, &input)
    }

    // ----- builds -------------------------------------------------------------------------

    pub fn builds(&self) -> Result<Vec<Build>> {
        self.db.list_builds()
    }
    pub fn build(&self, id: &str) -> Result<Build> {
        self.db.get_build(id)
    }
    pub fn create_build(&self, name: &str, description: &str) -> Result<Build> {
        if name.trim().is_empty() {
            return Err(Error::Invalid("build name is empty".into()));
        }
        self.db.insert_build(name, description)
    }
    pub fn update_build(&self, id: &str, name: &str, description: &str) -> Result<Build> {
        self.db.update_build(id, name, description)
    }
    pub fn delete_build(&self, id: &str) -> Result<()> {
        self.db.delete_build(id)
    }
    pub fn build_items(&self, build_id: &str) -> Result<Vec<BuildItem>> {
        self.db.list_build_items(build_id)
    }
    pub fn set_build_item(&self, build_id: &str, item_id: &str, quantity: i64) -> Result<()> {
        if self.db.get_build(build_id)?.status == BuildStatus::Built {
            return Err(Error::Invalid("reopen the build before changing its parts".into()));
        }
        self.db.set_build_item(build_id, item_id, quantity)
    }
    /// Built = parts leave stock; Planned = they come back.
    pub fn set_build_status(&self, id: &str, status: BuildStatus) -> Result<Build> {
        self.db.set_build_status(id, status)
    }

    // ----- export -------------------------------------------------------------------------

    /// Writes the catalogue to `path` as JSON (everything) or CSV (items only).
    pub fn export_catalogue(&self, format: ExportFormat, path: &Path) -> Result<()> {
        let text = match format {
            ExportFormat::Json => export::to_json(&self.db)?,
            ExportFormat::Csv => export::to_csv(&self.db)?,
        };
        std::fs::write(path, text)?;
        Ok(())
    }

    // ----- jobs & settings ----------------------------------------------------------------

    pub fn job(&self, id: &str) -> Result<Job> {
        self.db.get_job(id)
    }
    pub fn recent_jobs(&self, limit: usize) -> Result<Vec<Job>> {
        self.db.list_recent_jobs(limit)
    }
    pub fn retry_job(&self, id: &str) -> Result<Job> {
        self.db.requeue_job(id)
    }
    pub fn usage(&self) -> Result<UsageTotals> {
        self.db.usage_totals()
    }
    pub fn settings(&self) -> Result<Settings> {
        self.db.settings()
    }
    pub fn save_settings(&self, s: &Settings) -> Result<Settings> {
        self.db.save_settings(s)?;
        self.db.settings()
    }
}
