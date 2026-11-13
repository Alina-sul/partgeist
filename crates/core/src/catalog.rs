//! Service façade. The UI layers call only this; it composes the database, image pipeline and
//! job queue and holds the few rules that span them (e.g. what happens when an analysis is
//! accepted).

use std::path::Path;
use std::sync::Arc;

use crate::db::Db;
use crate::export;
use crate::images;
use crate::jobs::{
    AnalyzeInput, AskInput, ChatInput, Correction, DeepDiveInput, Listeners, RewriteInput, SketchInput,
    TranslateInput, Worker,
};
use crate::models::*;
use crate::paths::Paths;
use crate::{Error, Result};

pub struct Partgeist {
    db: Arc<Db>,
    paths: Paths,
}

impl Partgeist {
    /// Opens (or creates) the catalogue at `paths` and starts the job worker.
    pub fn open(paths: Paths, listeners: Listeners) -> Result<Self> {
        let db = Arc::new(Db::open(&paths.db_file())?);
        Worker::start(Arc::clone(&db), paths.clone(), listeners);
        Ok(Self { db, paths })
    }

    /// Database only, no worker: for tests and read-only tooling.
    pub fn open_without_worker(paths: Paths) -> Result<Self> {
        let db = Arc::new(Db::open(&paths.db_file())?);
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
        // Typed in the UI language: in Hebrew mode the text is both the key and the label.
        match self.db.settings()?.language {
            Language::He => self.db.insert_category(parent_id, name, Some(name)),
            Language::En => self.db.insert_category(parent_id, name, None),
        }
    }
    /// Renames in the UI language: Hebrew mode edits the Hebrew label, English the key.
    pub fn rename_category(&self, id: &str, name: &str) -> Result<()> {
        match self.db.settings()?.language {
            Language::He => self.db.set_category_name_he(id, name),
            Language::En => self.db.rename_category(id, name),
        }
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
    /// Deletes the item, its blueprint and everything that cascades (notes, chat, build lines).
    pub fn delete_item(&self, id: &str) -> Result<()> {
        let _ = std::fs::remove_dir_all(self.paths.item_image_dir(id));
        self.db.delete_item(id)
    }

    // ----- photos & identification -------------------------------------------------------

    /// Stages a photo for identification and returns its path. Nothing is kept after the
    /// analysis is resolved: the item's picture is the blueprint Claude draws.
    pub fn import_photo(&self, source: &Path) -> Result<String> {
        Ok(images::stage_photo(&self.paths, source)?.to_string_lossy().into_owned())
    }

    /// Removes a staged photo the user dropped from the tray without identifying it.
    pub fn discard_photo(&self, path: &str) -> Result<()> {
        if !Path::new(path).starts_with(self.paths.photos_dir()) {
            return Err(Error::Invalid("not a staged photo".into()));
        }
        let _ = std::fs::remove_file(path);
        Ok(())
    }

    /// One identification for one part, from one or more staged photos of it.
    pub fn start_analysis(&self, photo_paths: &[String]) -> Result<Job> {
        let Some(first) = photo_paths.first() else {
            return Err(Error::Invalid("no photos".into()));
        };
        if let Some(missing) = photo_paths.iter().find(|p| !Path::new(p).is_file()) {
            return Err(Error::Invalid(format!("photo not found: {missing}")));
        }
        let model = self.db.settings()?.model_analyze;
        let input = serde_json::to_value(AnalyzeInput {
            photo_paths: photo_paths.to_vec(),
            model,
            correction: None,
        })?;
        self.db.insert_job(JobKind::Analyze, None, Some(first), &input)
    }

    /// Runs the identification again on the same photos with the owner's note on what was
    /// wrong. The rejected job stays as history; the new job owns the photos from here on.
    pub fn reidentify(&self, job_id: &str, note: &str) -> Result<Job> {
        if note.trim().is_empty() {
            return Err(Error::Invalid("say what was wrong".into()));
        }
        let row = self.db.get_job_row(job_id)?;
        let mut input: AnalyzeInput = serde_json::from_value(row.input)?;
        let previous_title = match row.job.output {
            Some(JobOutput::Analysis(p)) => p.title,
            _ => "-".into(),
        };
        input.correction = Some(Correction { previous_title, note: note.trim().into() });
        let first = input.photo_paths.first().cloned();
        let value = serde_json::to_value(&input)?;
        self.db.insert_job(JobKind::Analyze, None, first.as_deref(), &value)
    }

    /// Applies the user's decision and removes the staged photos. Creating an item (or merging
    /// into one that has no blueprint yet) queues the sketch job.
    pub fn resolve_analysis(&self, job_id: &str, decision: AnalysisDecision) -> Result<Option<Item>> {
        let row = self.db.get_job_row(job_id)?;
        let result = match decision {
            AnalysisDecision::Create { draft } => {
                let item = self.db.insert_item(&draft)?;
                self.request_sketch(&item.id)?;
                Some(item)
            }
            AnalysisDecision::Merge { item_id, quantity } => {
                let item = self.db.adjust_count(&item_id, quantity.max(0))?;
                if item.sketch_path.is_none() {
                    self.request_sketch(&item.id)?;
                }
                Some(item)
            }
            AnalysisDecision::Discard => None,
        };
        if let Ok(input) = serde_json::from_value::<AnalyzeInput>(row.input) {
            for photo in input.photo_paths {
                let _ = std::fs::remove_file(photo);
            }
        }
        Ok(result)
    }

    /// Queues a translation of the item into the current UI language. `None` when the item is
    /// already in that language, already translated, or a translation is in flight.
    pub fn request_translation(&self, item_id: &str) -> Result<Option<Job>> {
        let item = self.db.get_item(item_id)?;
        let settings = self.db.settings()?;
        if item.language == settings.language || self.db.has_translation(item_id, settings.language)? {
            return Ok(None);
        }
        self.queue_translation(item_id, &settings)
    }

    /// After a language switch: one translation job per item that has none in the new
    /// language, so grids catch up without visiting every item. Already-queued items are skipped.
    pub fn request_missing_translations(&self) -> Result<Vec<Job>> {
        let settings = self.db.settings()?;
        let mut jobs = Vec::new();
        for id in self.db.items_missing_translation(settings.language)? {
            if let Some(job) = self.queue_translation(&id, &settings)? {
                jobs.push(job);
            }
        }
        Ok(jobs)
    }

    fn queue_translation(&self, item_id: &str, settings: &Settings) -> Result<Option<Job>> {
        if self.db.has_active_job(JobKind::Translate, item_id)? {
            return Ok(None);
        }
        let input = serde_json::to_value(TranslateInput {
            item_id: item_id.into(),
            lang: settings.language,
            model: settings.model_chat.clone(),
        })?;
        Ok(Some(self.db.insert_job(JobKind::Translate, Some(item_id), None, &input)?))
    }

    /// Rewrites the item's source text in the beginner style; None while one is already running.
    pub fn request_rewrite(&self, item_id: &str) -> Result<Option<Job>> {
        self.db.get_item(item_id)?;
        if self.db.has_active_job(JobKind::Rewrite, item_id)? {
            return Ok(None);
        }
        let model = self.db.settings()?.model_chat;
        let input = serde_json::to_value(RewriteInput { item_id: item_id.into(), model })?;
        Ok(Some(self.db.insert_job(JobKind::Rewrite, Some(item_id), None, &input)?))
    }

    /// Queues a blueprint drawing for the item; replaces any existing sketch when it finishes.
    pub fn request_sketch(&self, item_id: &str) -> Result<Job> {
        self.db.get_item(item_id)?;
        let model = self.db.settings()?.model_analyze;
        let input = serde_json::to_value(SketchInput { item_id: item_id.into(), model })?;
        self.db.insert_job(JobKind::Sketch, Some(item_id), None, &input)
    }

    pub fn builds_using_item(&self, item_id: &str) -> Result<Vec<(Build, i64)>> {
        self.db.builds_using_item(item_id)
    }

    /// Resolves a proposal's category path to a category id, creating missing leaves.
    pub fn category_for_path(&self, path: &[String], path_he: &[String]) -> Result<Category> {
        match self.db.ensure_category_path(path, path_he) {
            Ok(c) => Ok(c),
            Err(_) => self.db.ensure_category_path(&["Other".to_string()], &["אחר".to_string()]),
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
    /// Stops a queued or running job (kills the `claude` process group) and marks it failed.
    pub fn cancel_job(&self, id: &str) -> Result<Job> {
        let row = self.db.get_job_row(id)?;
        if let Some(pid) = row.pid {
            crate::claude::runner::kill_group(pid);
        }
        self.db.mark_job_cancelled(id)?;
        self.db.get_job(id)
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
