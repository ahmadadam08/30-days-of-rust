use axum::body::Body;
use axum::http::{Request, StatusCode};
use clap::Parser;
use http_body_util::BodyExt;
use rustpulse::api::{ApiState, build_router};
use rustpulse::cli::{Commands, RustPulseCli};
use rustpulse::models::{RawPageInput, ScrapeRequest, ScrapeSummary, ScrapedRecord};
use rustpulse::scraper_engine::{ScraperConfig, ScraperEngine};
use rustpulse::storage::SqliteRepository;
use tower::ServiceExt;

#[test]
fn smoke_day29_cli_parses() {
    let cli = RustPulseCli::try_parse_from(["rustpulse", "serve", "--port", "4000"]).unwrap();
    assert_eq!(
        cli.command,
        Commands::Serve {
            host: String::from("127.0.0.1"),
            port: 4000,
        }
    );
}

#[test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 29"]
fn day29_cli_subcommands_parse() {
    let scrape = RustPulseCli::try_parse_from([
        "rustpulse",
        "--db",
        "custom.db",
        "scrape",
        "https://example.com",
        "--concurrency",
        "6",
    ])
    .unwrap();
    assert_eq!(scrape.db, "custom.db");

    let export = RustPulseCli::try_parse_from(["rustpulse", "export", "--format", "json"]).unwrap();
    assert_eq!(
        export.command,
        Commands::Export {
            format: String::from("json")
        }
    );
}

#[tokio::test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 29"]
async fn day29_api_health_and_records_flow() {
    let repo = SqliteRepository::open_in_memory().unwrap();
    repo.init_schema().unwrap();
    let engine = ScraperEngine::new(ScraperConfig::default()).unwrap();
    let app = build_router(ApiState { repo, engine });

    let health = app
        .clone()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);

    let html = include_str!("../fixtures/sample_feed.html");
    let req_body = serde_json::to_vec(&ScrapeRequest {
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
                .body(Body::from(req_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(scrape_res.status(), StatusCode::OK);
    let summary_bytes = scrape_res.into_body().collect().await.unwrap().to_bytes();
    let summary: ScrapeSummary = serde_json::from_slice(&summary_bytes).unwrap();
    assert_eq!(summary.records_saved, 3);

    let list_res = app
        .oneshot(Request::get("/api/records").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(list_res.status(), StatusCode::OK);
    let rows_bytes = list_res.into_body().collect().await.unwrap().to_bytes();
    let rows: Vec<ScrapedRecord> = serde_json::from_slice(&rows_bytes).unwrap();
    assert_eq!(rows.len(), 3);
}

#[tokio::test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 29"]
async fn day29_api_not_found_returns_json_404() {
    let repo = SqliteRepository::open_in_memory().unwrap();
    repo.init_schema().unwrap();
    let engine = ScraperEngine::new(ScraperConfig::default()).unwrap();
    let app = build_router(ApiState { repo, engine });

    let res = app
        .oneshot(
            Request::get("/api/records/9999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
