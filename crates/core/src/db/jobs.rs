use rusqlite::{params, OptionalExtension, Row};

use super::{new_id, now, Db};
use crate::models::{Job, JobKind, JobOutput, JobStatus, UsageTotals};
use crate::{Error, Result};

const COLS: &str = "id, kind, status, item_id, photo_path, output, error, cost_usd, input_tokens,
    output_tokens, created_at, updated_at";

fn kind_str(k: JobKind) -> &'static str {
    match k {
        JobKind::Analyze => "analyze",
        JobKind::Chat => "chat",
        JobKind::DeepDive => "deep_dive",
        JobKind::Ask => "ask",
        JobKind::Sketch => "sketch",
        JobKind::Translate => "translate",
        JobKind::Rewrite => "rewrite",
    }
}
fn status_str(s: JobStatus) -> &'static str {
    match s {
        JobStatus::Queued => "queued",
        JobStatus::Running => "running",
        JobStatus::Done => "done",
        JobStatus::Failed => "failed",
    }
}
fn parse_kind(s: &str) -> JobKind {
    match s {
        "analyze" => JobKind::Analyze,
        "chat" => JobKind::Chat,
        "ask" => JobKind::Ask,
        "sketch" => JobKind::Sketch,
        "translate" => JobKind::Translate,
        "rewrite" => JobKind::Rewrite,
        _ => JobKind::DeepDive,
    }
}
fn parse_status(s: &str) -> JobStatus {
    match s {
        "queued" => JobStatus::Queued,
        "running" => JobStatus::Running,
        "done" => JobStatus::Done,
        _ => JobStatus::Failed,
    }
}

fn row_to_job(r: &Row) -> rusqlite::Result<Job> {
    let kind: String = r.get(1)?;
    let status: String = r.get(2)?;
    let output: Option<String> = r.get(5)?;
    Ok(Job {
        id: r.get(0)?,
        kind: parse_kind(&kind),
        status: parse_status(&status),
        item_id: r.get(3)?,
        photo_path: r.get(4)?,
        output: output.and_then(|o| serde_json::from_str::<JobOutput>(&o).ok()),
        error: r.get(6)?,
        cost_usd: r.get(7)?,
        input_tokens: r.get(8)?,
        output_tokens: r.get(9)?,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

/// Internal view used by the worker; `input` is the kind-specific JSON payload.
pub struct JobRow {
    pub job: Job,
    pub input: serde_json::Value,
    pub pid: Option<i64>,
}

impl Db {
    pub fn insert_job(
        &self,
        kind: JobKind,
        item_id: Option<&str>,
        photo_path: Option<&str>,
        input: &serde_json::Value,
    ) -> Result<Job> {
        let id = new_id();
        let ts = now();
        self.conn().execute(
            "INSERT INTO jobs(id, kind, status, item_id, photo_path, input, created_at, updated_at)
             VALUES (?1,?2,'queued',?3,?4,?5,?6,?6)",
            params![id, kind_str(kind), item_id, photo_path, input.to_string(), ts],
        )?;
        self.get_job(&id)
    }

    /// A job of this kind is queued or running for the item.
    pub fn has_active_job(&self, kind: JobKind, item_id: &str) -> Result<bool> {
        let n: i64 = self.conn().query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind = ?1 AND item_id = ?2 AND status IN ('queued', 'running')",
            params![kind_str(kind), item_id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    pub fn get_job(&self, id: &str) -> Result<Job> {
        self.conn()
            .query_row(&format!("SELECT {COLS} FROM jobs WHERE id = ?1"), [id], row_to_job)
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("job {id}")))
    }

    pub fn get_job_row(&self, id: &str) -> Result<JobRow> {
        let job = self.get_job(id)?;
        let (input, pid): (String, Option<i64>) =
            self.conn().query_row("SELECT input, pid FROM jobs WHERE id = ?1", [id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
        Ok(JobRow { job, input: serde_json::from_str(&input)?, pid })
    }

    pub fn list_jobs_by_status(&self, status: JobStatus) -> Result<Vec<Job>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare(&format!("SELECT {COLS} FROM jobs WHERE status = ?1 ORDER BY created_at"))?;
        let rows = stmt.query_map([status_str(status)], row_to_job)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Unfinished jobs plus the recent finished ones, for the activity panel.
    pub fn list_recent_jobs(&self, limit: usize) -> Result<Vec<Job>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLS} FROM jobs ORDER BY (status IN ('queued','running')) DESC, created_at DESC LIMIT ?1"
        ))?;
        let rows = stmt.query_map([limit as i64], row_to_job)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn mark_job_running(&self, id: &str, pid: i64) -> Result<()> {
        self.conn().execute(
            "UPDATE jobs SET status = 'running', pid = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, pid, now()],
        )?;
        Ok(())
    }

    pub fn mark_job_done(
        &self,
        id: &str,
        output: &JobOutput,
        cost_usd: Option<f64>,
        input_tokens: Option<i64>,
        output_tokens: Option<i64>,
    ) -> Result<()> {
        self.conn().execute(
            "UPDATE jobs SET status = 'done', output = ?2, cost_usd = ?3, input_tokens = ?4,
                output_tokens = ?5, error = NULL, updated_at = ?6 WHERE id = ?1",
            params![id, serde_json::to_string(output)?, cost_usd, input_tokens, output_tokens, now()],
        )?;
        Ok(())
    }

    pub fn mark_job_failed(&self, id: &str, error: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE jobs SET status = 'failed', error = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, error, now()],
        )?;
        Ok(())
    }

    /// Marks a queued or running job as cancelled by the user; done/failed jobs are left alone.
    pub fn mark_job_cancelled(&self, id: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE jobs SET status = 'failed', error = 'cancelled', pid = NULL, updated_at = ?2
                WHERE id = ?1 AND status IN ('queued', 'running')",
            params![id, now()],
        )?;
        Ok(())
    }

    /// Re-queue a failed job (e.g. after fixing the `claude` path).
    pub fn requeue_job(&self, id: &str) -> Result<Job> {
        self.conn().execute(
            "UPDATE jobs SET status = 'queued', pid = NULL, error = NULL, updated_at = ?2 WHERE id = ?1",
            params![id, now()],
        )?;
        self.get_job(id)
    }

    pub fn usage_totals(&self) -> Result<UsageTotals> {
        Ok(self.conn().query_row(
            "SELECT COUNT(*), COALESCE(SUM(cost_usd),0), COALESCE(SUM(input_tokens),0),
                    COALESCE(SUM(output_tokens),0) FROM jobs WHERE status = 'done'",
            [],
            |r| {
                Ok(UsageTotals {
                    jobs: r.get(0)?,
                    cost_usd: r.get(1)?,
                    input_tokens: r.get(2)?,
                    output_tokens: r.get(3)?,
                })
            },
        )?)
    }
}
