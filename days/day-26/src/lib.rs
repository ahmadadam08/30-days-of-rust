use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use axum::Router;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Lifecycle state of an asynchronous scrape/parse job.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Completed { extracted_count: usize },
    Failed { error: String },
}

/// Metadata tracking a single job.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobRecord {
    pub id: String,
    pub source_url: String,
    pub status: JobStatus,
    pub created_at: DateTime<Utc>,
}

/// Parsed record stored in SQLite by a background job.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExtractedItem {
    pub id: i64,
    pub source_url: String,
    pub title: String,
}

/// Request body for `POST /jobs`.
#[derive(Debug, Serialize, Deserialize)]
pub struct SubmitJobRequest {
    pub source_url: String,
    pub html: String,
}

/// Errors for the job pipeline API.
#[derive(Debug, Error)]
pub enum JobApiError {
    #[error("job '{0}' not found")]
    NotFound(String),

    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),
}

impl IntoResponse for JobApiError {
    fn into_response(self) -> Response {
        let _ = StatusCode::NOT_FOUND;
        todo!("Day 26: implement IntoResponse for JobApiError")
    }
}

/// Coordinates background HTML extraction jobs and SQLite persistence.
#[derive(Clone)]
pub struct JobManager {
    pub jobs: Arc<RwLock<HashMap<String, JobRecord>>>,
    pub db: Arc<Mutex<Connection>>,
    pub next_seq: Arc<Mutex<u64>>,
}

impl JobManager {
    /// Initializes an in-memory SQLite schema and empty job registry.
    pub fn new_in_memory() -> Result<Self, JobApiError> {
        let _ = (scraper::Html::parse_document(""), tracing::Level::INFO);
        todo!("Day 26: implement JobManager::new_in_memory")
    }

    /// Registers a queued job and spawns an async task to parse headings/links and persist to SQLite.
    pub fn enqueue_html_job(&self, _req: SubmitJobRequest) -> JobRecord {
        todo!("Day 26: implement JobManager::enqueue_html_job")
    }

    /// Retrieves job status by ID.
    pub fn get_job(&self, _id: &str) -> Option<JobRecord> {
        todo!("Day 26: implement JobManager::get_job")
    }

    /// Lists all extracted items saved in SQLite.
    pub fn list_records(&self) -> Result<Vec<ExtractedItem>, JobApiError> {
        todo!("Day 26: implement JobManager::list_records")
    }
}

/// Builds Axum router with `POST /jobs`, `GET /jobs/{id}`, and `GET /records`.
pub fn build_job_router(_manager: JobManager) -> Router {
    todo!("Day 26: implement build_job_router")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn smoke_day_26_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-26");
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 26"]
    async fn test_submit_background_job_and_poll() {
        let manager = JobManager::new_in_memory().unwrap();
        let app = build_job_router(manager);

        let payload = serde_json::to_vec(&SubmitJobRequest {
            source_url: String::from("https://example.com"),
            html: String::from(
                "<html><body><h1>First Title</h1><h1>Second Title</h1></body></html>",
            ),
        })
        .unwrap();

        let post_res = app
            .clone()
            .oneshot(
                Request::post("/jobs")
                    .header("content-type", "application/json")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(post_res.status(), StatusCode::ACCEPTED);
        let bytes = post_res.into_body().collect().await.unwrap().to_bytes();
        let job: JobRecord = serde_json::from_slice(&bytes).unwrap();

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        let status_res = app
            .clone()
            .oneshot(
                Request::get(format!("/jobs/{}", job.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(status_res.status(), StatusCode::OK);
        let status_bytes = status_res.into_body().collect().await.unwrap().to_bytes();
        let updated: JobRecord = serde_json::from_slice(&status_bytes).unwrap();
        assert_eq!(updated.status, JobStatus::Completed { extracted_count: 2 });

        let rec_res = app
            .oneshot(Request::get("/records").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let rec_bytes = rec_res.into_body().collect().await.unwrap().to_bytes();
        let items: Vec<ExtractedItem> = serde_json::from_slice(&rec_bytes).unwrap();
        assert_eq!(items.len(), 2);
    }
}
