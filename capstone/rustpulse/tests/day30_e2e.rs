use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use rustpulse::api::{ApiState, build_router};
use rustpulse::models::{RawPageInput, ScrapeRequest, ScrapedRecord};
use rustpulse::scraper_engine::{ScraperConfig, ScraperEngine};
use rustpulse::storage::SqliteRepository;
use tower::ServiceExt;

#[test]
fn smoke_day30_e2e_ready() {
    assert_eq!(env!("CARGO_PKG_NAME"), "rustpulse");
}

#[tokio::test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 30"]
async fn day30_full_e2e_scrape_query_and_csv_export() {
    let repo = SqliteRepository::open_in_memory().unwrap();
    repo.init_schema().unwrap();
    let engine = ScraperEngine::new(ScraperConfig::default()).unwrap();
    let app = build_router(ApiState { repo, engine });

    let html = include_str!("../fixtures/sample_feed.html");
    let payload = serde_json::to_vec(&ScrapeRequest {
        urls: vec![],
        raw_pages: vec![RawPageInput {
            source_url: String::from("https://example.com/feed"),
            html: html.to_string(),
        }],
        selector: String::from("article.pulse-item"),
        max_concurrency: 2,
    })
    .unwrap();

    let scrape_res = app
        .clone()
        .oneshot(
            Request::post("/api/scrape")
                .header("content-type", "application/json")
                .body(Body::from(payload))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(scrape_res.status(), StatusCode::OK);

    let query_res = app
        .clone()
        .oneshot(
            Request::get("/api/records?q=Tokio&limit=5")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(query_res.status(), StatusCode::OK);
    let query_bytes = query_res.into_body().collect().await.unwrap().to_bytes();
    let filtered: Vec<ScrapedRecord> = serde_json::from_slice(&query_bytes).unwrap();
    assert_eq!(filtered.len(), 1);
    let id = filtered[0].id.unwrap();

    let detail_res = app
        .clone()
        .oneshot(
            Request::get(format!("/api/records/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(detail_res.status(), StatusCode::OK);

    let csv_res = app
        .oneshot(Request::get("/api/export/csv").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(csv_res.status(), StatusCode::OK);
    let csv_bytes = csv_res.into_body().collect().await.unwrap().to_bytes();
    let csv_text = String::from_utf8(csv_bytes.to_vec()).unwrap();
    assert!(csv_text.contains("Rust Edition 2024 Released"));
    assert!(csv_text.contains("Bounded Concurrency in Tokio"));
}
