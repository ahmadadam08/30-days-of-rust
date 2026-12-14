use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stored item in shared in-memory state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteRecord {
    pub id: u64,
    pub title: String,
}

/// Request payload to create a `NoteRecord`.
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateNote {
    pub title: String,
}

/// Standardized HTTP API error mapped to JSON responses via `IntoResponse`.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("note with id {0} not found")]
    NotFound(u64),

    #[error("invalid input: {0}")]
    BadRequest(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let _ = (StatusCode::BAD_REQUEST, Json(serde_json::json!({})));
        todo!("Day 23: implement IntoResponse for ApiError")
    }
}

/// Thread-safe shared application state.
#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub inner: Arc<RwLock<StoreInner>>,
}

#[derive(Debug, Default)]
pub struct StoreInner {
    pub next_id: u64,
    pub records: HashMap<u64, NoteRecord>,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Builds CRUD router (`POST /items`, `GET /items`, `GET /items/{id}`, `DELETE /items/{id}`).
pub fn build_router(_state: AppState) -> Router {
    todo!("Day 23: implement stateful CRUD router")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn smoke_day_23_ready() {
        let state = AppState::new();
        assert!(state.inner.read().unwrap().records.is_empty());
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 23"]
    async fn test_crud_and_error_json() {
        let app = build_router(AppState::new());

        // Create empty title -> 400 JSON error
        let bad = app
            .clone()
            .oneshot(
                Request::post("/items")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"title":"   "}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

        // Create valid item -> 201
        let created = app
            .clone()
            .oneshot(
                Request::post("/items")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"title":"Belajar State"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::CREATED);
        let bytes = created.into_body().collect().await.unwrap().to_bytes();
        let rec: NoteRecord = serde_json::from_slice(&bytes).unwrap();

        // Get by ID -> 200
        let fetched = app
            .clone()
            .oneshot(
                Request::get(format!("/items/{}", rec.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fetched.status(), StatusCode::OK);

        // Delete -> 204, then missing -> 404
        let deleted = app
            .clone()
            .oneshot(
                Request::delete(format!("/items/{}", rec.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

        let missing = app
            .oneshot(
                Request::get(format!("/items/{}", rec.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    }
}
