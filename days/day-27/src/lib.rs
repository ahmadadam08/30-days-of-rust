use std::borrow::Cow;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Returns a URL-safe lowercase slug, borrowing without allocation if already clean.
pub fn normalize_slug_cow(_input: &str) -> Cow<'_, str> {
    todo!("Day 27: implement normalize_slug_cow using Cow::Borrowed / Cow::Owned")
}

/// Trims and filters out empty titles using `Vec::with_capacity` to minimize reallocations.
pub fn collect_clean_titles(_raw_titles: &[&str]) -> Vec<String> {
    todo!("Day 27: implement collect_clean_titles with Vec::with_capacity")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleDto {
    pub id: i64,
    pub slug: String,
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateArticleDto {
    pub title: String,
}

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("invalid title")]
    EmptyTitle,

    #[error("sqlite error: {0}")]
    Db(#[from] rusqlite::Error),
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let _ = StatusCode::BAD_REQUEST;
        todo!("Day 27: implement IntoResponse for ServerError")
    }
}

/// Self-contained application backend tested end-to-end in `tests/api_integration.rs`.
#[derive(Clone)]
pub struct AppServer {
    pub db: Arc<Mutex<Connection>>,
}

impl AppServer {
    pub fn new_in_memory() -> Result<Self, ServerError> {
        let _ = tracing::Level::INFO;
        todo!("Day 27: implement AppServer::new_in_memory")
    }

    pub fn router(&self) -> Router {
        todo!("Day 27: implement AppServer::router with GET/POST /articles")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_27_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-27");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 27"]
    fn test_normalize_slug_cow_zero_alloc_when_clean() {
        let clean = normalize_slug_cow("rust-pulse-api");
        assert!(matches!(clean, Cow::Borrowed("rust-pulse-api")));

        let dirty = normalize_slug_cow("Rust Pulse API!");
        assert!(matches!(dirty, Cow::Owned(_)));
        assert_eq!(dirty.as_ref(), "rust-pulse-api");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 27"]
    fn test_collect_clean_titles() {
        let out = collect_clean_titles(&["  Axum ", "", "  ", "Tokio"]);
        assert_eq!(out, vec!["Axum", "Tokio"]);
    }
}
