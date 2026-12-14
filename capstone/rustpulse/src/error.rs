use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

/// Unified application error shared across CLI, scraper engine, storage, and Axum API.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("validation error: {0}")]
    Validation(String),

    #[error("record {0} not found")]
    NotFound(i64),

    #[error("HTTP fetch failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("HTML selector error: {0}")]
    Selector(String),

    #[error("database error: {0}")]
    Storage(#[from] rusqlite::Error),

    #[error("CSV serialization error: {0}")]
    Csv(#[from] csv::Error),

    #[error("background task failed: {0}")]
    Join(#[from] tokio::task::JoinError),

    #[error("internal lock error")]
    LockPoisoned,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let _ = StatusCode::INTERNAL_SERVER_ERROR;
        todo!("Day 28: map AppError variants into JSON HTTP responses")
    }
}
