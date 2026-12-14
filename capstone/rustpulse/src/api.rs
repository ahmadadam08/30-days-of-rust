use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::scraper_engine::ScraperEngine;
use crate::storage::SqliteRepository;

/// Shared Axum application state injected into HTTP handlers.
#[derive(Clone)]
pub struct ApiState {
    pub repo: SqliteRepository,
    pub engine: ScraperEngine,
}

/// Builds the Axum 0.8 REST API router with routes:
/// - `GET /health`
/// - `POST /api/scrape`
/// - `GET /api/records`
/// - `GET /api/records/{id}`
/// - `GET /api/export/csv`
pub fn build_router(_state: ApiState) -> Router {
    let _ = (TraceLayer::new_for_http(), CorsLayer::permissive());
    let _ = tracing::Level::INFO;
    todo!("Day 29: implement RustPulse Axum 0.8 router")
}
