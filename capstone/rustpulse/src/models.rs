use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Supported export formats for CLI and API responses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Json,
    Csv,
}

/// A single structured item extracted from an HTML page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrapedRecord {
    pub id: Option<i64>,
    pub source_url: String,
    pub title: String,
    pub link: Option<String>,
    pub summary: String,
    pub scraped_at: DateTime<Utc>,
}

/// Request payload for `POST /api/scrape`.
///
/// Accepts either live `urls` or inline `(source_url, html)` `raw_pages` for deterministic runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrapeRequest {
    #[serde(default)]
    pub urls: Vec<String>,
    #[serde(default)]
    pub raw_pages: Vec<RawPageInput>,
    #[serde(default = "default_selector")]
    pub selector: String,
    #[serde(default = "default_concurrency")]
    pub max_concurrency: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawPageInput {
    pub source_url: String,
    pub html: String,
}

fn default_selector() -> String {
    String::from("article.pulse-item")
}

fn default_concurrency() -> usize {
    4
}

/// Summary returned after completing a scrape batch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScrapeSummary {
    pub pages_processed: usize,
    pub records_saved: usize,
    pub errors: Vec<String>,
}

/// Query filters for listing persisted records (`GET /api/records`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RecordQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}
