//! Partgeist core: everything except the window.
//!
//! The crate is UI-agnostic so the Tauri shell, the dev CLI and the tests all drive the same
//! code. Entry point is [`Partgeist`], a service façade over the database, the image pipeline,
//! the Claude runner and the durable job queue.

pub mod catalog;
pub mod claude;
pub mod color;
pub mod config;
pub mod db;
pub mod error;
pub mod export;
pub mod images;
pub mod jobs;
pub mod models;
pub mod paths;

pub use catalog::Partgeist;
pub use error::{Error, Result};
