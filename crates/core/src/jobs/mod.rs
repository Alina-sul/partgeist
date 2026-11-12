//! Durable job queue. Jobs are rows in SQLite; the worker thread turns queued rows into
//! detached `claude` processes and ingests their output when they exit. Because state lives in
//! the DB and on disk, a restarted app simply re-attaches: live pids keep running, finished
//! outputs get ingested, queued jobs get started.

mod ingest;
mod inputs;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Child;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde_json::Value;
use tracing::{info, warn};

use crate::claude::{self, ClaudeCall, Tools};
use crate::config::{
    ANALYZE_MAX_TURNS, ASK_CATALOG_CAP, ASK_DESCRIPTION_CHARS, ASK_MAX_TURNS, CHAT_MAX_TURNS,
    DEDUP_CATALOG_CAP, JOB_POLL_MS, MAX_PARALLEL_JOBS, SKETCH_MAX_TURNS, TEXT_MAX_TURNS,
};
use crate::db::Db;
use crate::models::{Job, JobDelta, JobKind, JobStatus, Language};
use crate::paths::Paths;
use crate::{Error, Result};

pub use ingest::local_match;
pub use inputs::{
    AnalyzeInput, AskInput, ChatInput, Correction, DeepDiveInput, RewriteInput, SketchInput, TranslateInput,
};

/// Called with the job after every status change (used by the UI layer to emit events).
pub type JobListener = Arc<dyn Fn(&Job) + Send + Sync>;
/// Called with the text so far while a streaming reply is being written.
pub type DeltaListener = Arc<dyn Fn(&JobDelta) + Send + Sync>;

#[derive(Clone)]
pub struct Listeners {
    pub job: JobListener,
    pub delta: DeltaListener,
}

impl Listeners {
    pub fn silent() -> Self {
        Self { job: Arc::new(|_| {}), delta: Arc::new(|_| {}) }
    }
}

pub struct Worker {
    db: Arc<Db>,
    paths: Paths,
    listeners: Listeners,
    /// Children spawned in this process lifetime, so they can be reaped. Jobs inherited from
    /// a previous run are not here and are checked by pid instead.
    children: HashMap<String, Child>,
    /// Length of the partial text last emitted per streaming job, to emit only on change.
    streamed: HashMap<String, usize>,
}

impl Worker {
    pub fn start(db: Arc<Db>, paths: Paths, listeners: Listeners) -> thread::JoinHandle<()> {
        let mut worker = Worker { db, paths, listeners, children: HashMap::new(), streamed: HashMap::new() };
        thread::Builder::new()
            .name("partgeist-jobs".into())
            .spawn(move || worker.run())
            .expect("spawn job worker")
    }

    fn run(&mut self) {
        loop {
            if let Err(e) = self.tick() {
                warn!("job worker tick failed: {e}");
            }
            thread::sleep(Duration::from_millis(JOB_POLL_MS));
        }
    }

    fn tick(&mut self) -> Result<()> {
        let mut running = self.db.list_jobs_by_status(JobStatus::Running)?;
        running.retain(|job| !self.try_finish(job));
        for job in &running {
            self.emit_partial(job);
        }

        let mut slots = MAX_PARALLEL_JOBS.saturating_sub(running.len());
        for job in self.db.list_jobs_by_status(JobStatus::Queued)? {
            if slots == 0 {
                break;
            }
            match self.launch(&job) {
                Ok(()) => slots -= 1,
                Err(e) => {
                    warn!("job {} failed to launch: {e}", job.id);
                    self.db.mark_job_failed(&job.id, &e.to_string())?;
                    self.notify(&job.id);
                }
            }
        }
        Ok(())
    }

    /// Returns true if the job is no longer running (finished or failed).
    fn try_finish(&mut self, job: &Job) -> bool {
        let row = match self.db.get_job_row(&job.id) {
            Ok(r) => r,
            Err(_) => return true,
        };
        if row.job.status != JobStatus::Running {
            // Cancelled from outside while we were watching it: reap and forget.
            if let Some(mut child) = self.children.remove(&job.id) {
                let _ = child.kill();
                let _ = child.wait();
            }
            self.streamed.remove(&job.id);
            return true;
        }
        if self.still_running(&job.id, row.pid) {
            return false;
        }
        self.children.remove(&job.id);
        self.streamed.remove(&job.id);
        let raw = self.read_stdout(&job.id);
        let result = claude::parse_cli_output(&raw)
            .map_err(|e| self.with_stderr(&job.id, e))
            .and_then(|out| ingest::finish(&self.db, &self.paths, &row, &out));
        if let Err(e) = result {
            warn!("job {} failed: {e}", job.id);
            let _ = self.db.mark_job_failed(&job.id, &e.to_string());
        } else {
            info!("job {} done", job.id);
        }
        self.notify(&job.id);
        true
    }

    /// Our own child: reap with `try_wait`. Inherited pid: existence check.
    fn still_running(&mut self, job_id: &str, pid: Option<i64>) -> bool {
        match self.children.get_mut(job_id) {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => pid.is_some_and(claude::runner::pid_alive),
        }
    }

    fn read_stdout(&self, job_id: &str) -> String {
        std::fs::read_to_string(self.paths.job_dir(job_id).join("stdout.json")).unwrap_or_default()
    }

    /// Streams the reply text of chat jobs as it lands in the output file.
    fn emit_partial(&mut self, job: &Job) {
        if job.kind != JobKind::Chat {
            return;
        }
        let text = claude::partial_text(&self.read_stdout(&job.id));
        let seen = self.streamed.get(&job.id).copied().unwrap_or(0);
        if text.len() > seen {
            self.streamed.insert(job.id.clone(), text.len());
            (self.listeners.delta)(&JobDelta { job_id: job.id.clone(), item_id: job.item_id.clone(), text });
        }
    }

    fn with_stderr(&self, job_id: &str, err: Error) -> Error {
        let stderr =
            std::fs::read_to_string(self.paths.job_dir(job_id).join("stderr.txt")).unwrap_or_default();
        let tail: String = stderr.trim().chars().rev().take(300).collect::<String>().chars().rev().collect();
        if tail.is_empty() {
            err
        } else {
            Error::Claude(format!("{err} — stderr: {tail}"))
        }
    }

    fn launch(&mut self, job: &Job) -> Result<()> {
        let row = self.db.get_job_row(&job.id)?;
        let settings = self.db.settings()?;
        let bin = claude::resolve_claude_bin(&settings.claude_bin)?;
        let call = self.build_call(job.kind, &row.input, settings.language)?;
        let child = claude::spawn_detached(&bin, &call, &self.paths.job_dir(&job.id))?;
        let pid = child.id();
        self.children.insert(job.id.clone(), child);
        self.db.mark_job_running(&job.id, pid as i64)?;
        info!("job {} ({:?}) running as pid {pid}", job.id, job.kind);
        self.notify(&job.id);
        Ok(())
    }

    fn build_call(&self, kind: JobKind, input: &Value, lang: Language) -> Result<ClaudeCall> {
        match kind {
            JobKind::Analyze => self.analyze_call(serde_json::from_value(input.clone())?, lang),
            JobKind::Chat => self.chat_call(serde_json::from_value(input.clone())?, lang),
            JobKind::DeepDive => self.deep_dive_call(serde_json::from_value(input.clone())?, lang),
            JobKind::Ask => self.ask_call(serde_json::from_value(input.clone())?, lang),
            JobKind::Sketch => self.sketch_call(serde_json::from_value(input.clone())?),
            JobKind::Translate => self.translate_call(serde_json::from_value(input.clone())?),
            JobKind::Rewrite => self.rewrite_call(serde_json::from_value(input.clone())?),
        }
    }

    fn one_shot(prompt: String, system_prompt: String, model: String, max_turns: u32) -> ClaudeCall {
        ClaudeCall {
            prompt,
            system_prompt,
            json_schema: None,
            model,
            tools: Tools::None,
            max_turns,
            resume_session: None,
            persist_session: false,
            images: Vec::new(),
            stream: false,
        }
    }

    fn analyze_call(&self, input: AnalyzeInput, lang: Language) -> Result<ClaudeCall> {
        let categories = self.db.list_categories()?;
        let existing = self.db.list_item_summaries(DEDUP_CATALOG_CAP)?;
        let mut call = Self::one_shot(
            claude::analysis_prompt(
                &categories,
                &existing,
                input.photo_paths.len(),
                input.correction.as_ref(),
            ),
            with_language(&claude::analysis_system_prompt(), lang),
            input.model,
            ANALYZE_MAX_TURNS,
        );
        call.json_schema = Some(claude::analysis_schema());
        call.images = input.photo_paths.iter().map(PathBuf::from).collect();
        Ok(call)
    }

    fn chat_call(&self, input: ChatInput, lang: Language) -> Result<ClaudeCall> {
        let item = self.db.get_item(&input.item_id)?;
        let trail: Vec<String> =
            self.db.category_trail(&item.category_id)?.into_iter().map(|c| c.name).collect();
        let notes: Vec<String> = self.db.list_notes(&item.id)?.into_iter().map(|n| n.body).collect();
        Ok(ClaudeCall {
            prompt: input.text,
            system_prompt: claude::chat_system_prompt(&item, &trail, &notes, lang),
            json_schema: None,
            model: input.model,
            tools: if input.web_tools { Tools::Web } else { Tools::None },
            max_turns: CHAT_MAX_TURNS,
            resume_session: self.db.chat_session(&item.id)?,
            persist_session: true,
            images: Vec::new(),
            stream: true,
        })
    }

    fn deep_dive_call(&self, input: DeepDiveInput, lang: Language) -> Result<ClaudeCall> {
        let item = self.db.get_item(&input.item_id)?;
        let trail: Vec<String> =
            self.db.category_trail(&item.category_id)?.into_iter().map(|c| c.name).collect();
        Ok(Self::one_shot(
            claude::deep_dive_prompt(&item, &trail),
            with_language(claude::DEEP_DIVE_SYSTEM_PROMPT, lang),
            input.model,
            1,
        ))
    }

    fn sketch_call(&self, input: SketchInput) -> Result<ClaudeCall> {
        let item = self.db.get_item(&input.item_id)?;
        let trail: Vec<String> =
            self.db.category_trail(&item.category_id)?.into_iter().map(|c| c.name).collect();
        Ok(Self::one_shot(
            claude::sketch_prompt(&item, &trail),
            claude::SKETCH_SYSTEM_PROMPT.into(),
            input.model,
            SKETCH_MAX_TURNS,
        ))
    }

    fn translate_call(&self, input: TranslateInput) -> Result<ClaudeCall> {
        let item = self.db.get_item(&input.item_id)?;
        let mut call = Self::one_shot(
            claude::translate_prompt(&item, input.lang),
            claude::TRANSLATE_SYSTEM_PROMPT.into(),
            input.model,
            TEXT_MAX_TURNS,
        );
        call.json_schema = Some(claude::translate_schema());
        Ok(call)
    }

    fn rewrite_call(&self, input: RewriteInput) -> Result<ClaudeCall> {
        let item = self.db.get_item(&input.item_id)?;
        let mut call = Self::one_shot(
            claude::rewrite_prompt(&item),
            claude::rewrite_system_prompt(),
            input.model,
            TEXT_MAX_TURNS,
        );
        call.json_schema = Some(claude::translate_schema());
        Ok(call)
    }

    fn ask_call(&self, input: AskInput, lang: Language) -> Result<ClaudeCall> {
        let items = self.db.list_item_summaries(ASK_CATALOG_CAP)?;
        let mut call = Self::one_shot(
            claude::ask_prompt(&input.question, &items, ASK_DESCRIPTION_CHARS),
            with_language(claude::ASK_SYSTEM_PROMPT, lang),
            input.model,
            ASK_MAX_TURNS,
        );
        call.json_schema = Some(claude::ask_schema());
        Ok(call)
    }

    fn notify(&self, job_id: &str) {
        if let Ok(job) = self.db.get_job(job_id) {
            (self.listeners.job)(&job);
        }
    }
}

/// System prompt plus the (possibly empty) language rule.
fn with_language(system_prompt: &str, lang: Language) -> String {
    format!("{system_prompt}{}", claude::language_rule(lang))
}
