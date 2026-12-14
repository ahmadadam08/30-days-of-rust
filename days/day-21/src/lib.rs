use chrono::{DateTime, Utc};
use clap::Parser;
use serde::{Deserialize, Serialize};

/// CLI options for the Week 3 Concurrent Async Scraper mini-project.
#[derive(Debug, Clone, Parser)]
#[command(name = "day21-scraper", about = "Concurrent async web scraper CLI")]
pub struct ScraperCli {
    /// Target URLs to scrape
    #[arg(short, long)]
    pub urls: Vec<String>,

    /// Maximum concurrent workers
    #[arg(short, long, default_value_t = 4)]
    pub concurrency: usize,

    /// Output format (json or csv)
    #[arg(short, long, default_value = "json")]
    pub format: String,
}

/// Summary extracted from a single HTML document.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScrapedPage {
    pub url: String,
    pub title: String,
    pub link_count: usize,
    pub headings: Vec<String>,
    pub scraped_at: DateTime<Utc>,
}

/// Parses an HTML page into `ScrapedPage` using `scraper`.
pub fn parse_page_html(_url: &str, _html: &str) -> anyhow::Result<ScrapedPage> {
    let _ = (reqwest::StatusCode::OK, scraper::Html::parse_document(""));
    todo!("Day 21: implement parse_page_html")
}

/// Concurrently parses `(url, html)` pairs bounded by `max_concurrency` via `tokio::sync::Semaphore`.
pub async fn scrape_html_batch_bounded(
    _pages: Vec<(String, String)>,
    _max_concurrency: usize,
) -> anyhow::Result<Vec<ScrapedPage>> {
    todo!("Day 21: implement scrape_html_batch_bounded")
}

/// Exports scraped pages as pretty JSON.
pub fn export_pages_json(_pages: &[ScrapedPage]) -> anyhow::Result<String> {
    todo!("Day 21: implement export_pages_json")
}

/// Exports scraped pages as CSV (`url,title,link_count,headings_joined,scraped_at`).
pub fn export_pages_csv(_pages: &[ScrapedPage]) -> anyhow::Result<String> {
    let _ = csv::Writer::from_writer(Vec::<u8>::new());
    todo!("Day 21: implement export_pages_csv")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_21_ready() {
        let cli = ScraperCli::try_parse_from([
            "day21-scraper",
            "--urls",
            "https://example.com",
            "--format",
            "csv",
        ]);
        assert!(cli.is_ok());
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 21"]
    async fn test_scrape_html_batch_bounded_and_export() {
        let html = include_str!("../fixtures/catalog.html");
        let batch = vec![
            (String::from("https://example.com/1"), html.to_string()),
            (String::from("https://example.com/2"), html.to_string()),
        ];

        let pages = scrape_html_batch_bounded(batch, 2)
            .await
            .expect("batch scraped");
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].title, "Rust Learning Catalog");
        assert_eq!(pages[0].link_count, 3);
        assert_eq!(pages[0].headings, vec!["Core Rust", "Web & Async"]);

        let json = export_pages_json(&pages).expect("json export");
        assert!(json.contains("Rust Learning Catalog"));

        let csv_out = export_pages_csv(&pages).expect("csv export");
        assert!(csv_out.contains("Rust Learning Catalog"));
    }
}
