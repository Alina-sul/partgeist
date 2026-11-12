//! Where things live on disk.

use std::path::{Path, PathBuf};

use crate::config::{BUNDLE_ID, DB_FILE};
use crate::Result;

/// Resolved data directories for one installation.
#[derive(Debug, Clone)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    /// Default location: `~/Library/Application Support/<bundle id>`.
    pub fn default_root() -> Result<Self> {
        let dirs = directories::ProjectDirs::from("", "", BUNDLE_ID)
            .ok_or_else(|| crate::Error::Invalid("no home directory".into()))?;
        Self::at(dirs.data_dir())
    }

    /// Use an explicit root (tests, CLI `--data-dir`).
    pub fn at(root: &Path) -> Result<Self> {
        let paths = Self { root: root.to_path_buf() };
        std::fs::create_dir_all(paths.images_dir())?;
        std::fs::create_dir_all(paths.jobs_dir())?;
        Ok(paths)
    }

    pub fn db_file(&self) -> PathBuf {
        self.root.join(DB_FILE)
    }
    pub fn images_dir(&self) -> PathBuf {
        self.root.join("images")
    }
    pub fn image_dir(&self, image_id: &str) -> PathBuf {
        self.images_dir().join(image_id)
    }
    pub fn jobs_dir(&self) -> PathBuf {
        self.root.join("jobs")
    }
    pub fn job_dir(&self, job_id: &str) -> PathBuf {
        self.jobs_dir().join(job_id)
    }
}
