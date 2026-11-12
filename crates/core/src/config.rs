//! Tunable constants. Everything that someone might reasonably want to tweak lives here.

/// Longest edge of the image handed to Claude. ~1024×768 ≈ 1 000 image tokens.
pub const ANALYSIS_MAX_EDGE: u32 = 1024;
/// Longest edge of grid thumbnails.
pub const THUMB_MAX_EDGE: u32 = 480;
/// Longest edge of the blueprint sketch.
pub const SKETCH_MAX_EDGE: u32 = 1200;
/// Gaussian blur before edge detection; higher = fewer, cleaner lines.
pub const SKETCH_BLUR_SIGMA: f32 = 1.6;
/// Canny thresholds. Low keeps weak edges connected to strong ones.
pub const SKETCH_CANNY_LOW: f32 = 18.0;
pub const SKETCH_CANNY_HIGH: f32 = 48.0;
/// JPEG quality for derived variants.
pub const JPEG_QUALITY: u8 = 82;

/// How many existing items are listed in the identification prompt for dedup.
pub const DEDUP_CATALOG_CAP: usize = 400;
/// Normalised-title similarity (0..1) above which we suggest "you already have this".
pub const DEDUP_TITLE_SIMILARITY: f64 = 0.86;

/// Parallel `claude` subprocesses.
pub const MAX_PARALLEL_JOBS: usize = 2;
/// How often the worker polls running jobs, in milliseconds.
pub const JOB_POLL_MS: u64 = 700;
/// Hard ceiling per job so a runaway session cannot burn the budget.
pub const JOB_MAX_BUDGET_USD: &str = "0.60";
/// Turn caps per job kind.
pub const ANALYZE_MAX_TURNS: u32 = 4;
pub const CHAT_MAX_TURNS: u32 = 6;

/// Default search result size.
pub const SEARCH_LIMIT: usize = 60;

/// Bundle identifier, also the app-data folder name.
pub const BUNDLE_ID: &str = "com.partgeist.desktop";
pub const DB_FILE: &str = "partgeist.db";

/// Model alias used until the user picks one. Sonnet identifies parts well at a fraction of
/// the Opus/Fable price; "" would mean "whatever Claude Code defaults to".
pub const DEFAULT_MODEL: &str = "sonnet";
/// Catalogue rows included in an "ask the catalogue" prompt.
pub const ASK_CATALOG_CAP: usize = 400;
/// Characters of description kept per row in the ask prompt.
pub const ASK_DESCRIPTION_CHARS: usize = 90;
pub const ASK_MAX_TURNS: u32 = 1;

/// Settings keys (single source of truth for both Rust and the UI).
pub mod settings_keys {
    pub const MODEL_ANALYZE: &str = "model_analyze";
    pub const MODEL_CHAT: &str = "model_chat";
    pub const CHAT_WEB_TOOLS: &str = "chat_web_tools";
    pub const THEME: &str = "theme";
    pub const CLAUDE_BIN: &str = "claude_bin";
}
