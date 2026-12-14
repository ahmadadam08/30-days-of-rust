use rustpulse::models::{RawPageInput, RecordQuery};
use rustpulse::parser::{export_records_to_csv, parse_html_document};
use rustpulse::scraper_engine::{ScraperConfig, ScraperEngine};
use rustpulse::storage::SqliteRepository;

#[test]
fn smoke_day28_core_ready() {
    let repo = SqliteRepository::open_in_memory().expect("in-memory sqlite opens");
    let engine = ScraperEngine::new(ScraperConfig::default()).expect("engine builds");
    assert_eq!(engine.config.max_concurrency, 4);
    drop(repo);
}

#[test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 28"]
fn day28_parse_html_and_export_csv() {
    let html = include_str!("../fixtures/sample_feed.html");
    let records =
        parse_html_document("https://example.com/feed", html, "article.pulse-item").unwrap();
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].title, "Rust Edition 2024 Released");
    assert_eq!(
        records[0].link.as_deref(),
        Some("https://example.com/rust-2024")
    );

    let csv_text = export_records_to_csv(&records).unwrap();
    assert!(csv_text.contains("Rust Edition 2024 Released"));
    assert!(csv_text.contains("Building APIs with Axum 0.8"));
}

#[tokio::test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 28"]
async fn day28_scraper_engine_bounded_raw_pages() {
    let html = include_str!("../fixtures/sample_feed.html");
    let engine = ScraperEngine::new(ScraperConfig {
        max_concurrency: 2,
        ..ScraperConfig::default()
    })
    .unwrap();

    let pages = vec![
        RawPageInput {
            source_url: String::from("https://example.com/1"),
            html: html.to_string(),
        },
        RawPageInput {
            source_url: String::from("https://example.com/2"),
            html: html.to_string(),
        },
    ];
    let records = engine
        .scrape_raw_pages(pages, "article.pulse-item")
        .await
        .unwrap();
    assert_eq!(records.len(), 6);
}

#[test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan Capstone Day 28"]
fn day28_sqlite_repository_crud() {
    let html = include_str!("../fixtures/sample_feed.html");
    let records =
        parse_html_document("https://example.com/feed", html, "article.pulse-item").unwrap();

    let repo = SqliteRepository::open_in_memory().unwrap();
    repo.init_schema().unwrap();

    let saved = repo.save_records(&records).unwrap();
    assert_eq!(saved, 3);
    assert_eq!(repo.count_records().unwrap(), 3);

    let filtered = repo
        .list_records(&RecordQuery {
            q: Some(String::from("Axum")),
            limit: Some(10),
        })
        .unwrap();
    assert_eq!(filtered.len(), 1);
    let first_id = filtered[0].id.expect("id assigned by sqlite");
    let by_id = repo.get_record_by_id(first_id).unwrap().unwrap();
    assert_eq!(by_id.title, "Building APIs with Axum 0.8");
}
