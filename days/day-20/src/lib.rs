use reqwest::Client;
use scraper::{Html, Selector};

/// Parsed article item extracted from an HTML page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrapedArticle {
    pub title: String,
    pub href: String,
    pub summary: String,
}

/// Builds a reusable async `reqwest::Client` with timeout and User-Agent.
pub fn build_http_client(_timeout_secs: u64) -> anyhow::Result<Client> {
    todo!("Day 20: implement build_http_client")
}

/// Fetches raw HTML body from `url`, failing on non-2xx HTTP status.
pub async fn fetch_html(_client: &Client, _url: &str) -> anyhow::Result<String> {
    todo!("Day 20: implement fetch_html")
}

/// Extracts `article.post` items (`.title`, `a.link`, `.summary`) from an HTML string.
pub fn extract_articles_from_html(_html: &str) -> anyhow::Result<Vec<ScrapedArticle>> {
    let _ = (Html::parse_document(""), Selector::parse("a"));
    todo!("Day 20: implement extract_articles_from_html")
}

/// Extracts all non-empty `href` attributes from `a[href]` tags in order.
pub fn extract_links_from_html(_html: &str) -> anyhow::Result<Vec<String>> {
    todo!("Day 20: implement extract_links_from_html")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_20_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-20");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 20"]
    fn test_build_http_client() {
        assert!(build_http_client(10).is_ok());
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 20"]
    fn test_extract_articles_from_html() {
        let html = include_str!("../fixtures/sample_page.html");
        let articles = extract_articles_from_html(html).expect("parsed articles");
        assert_eq!(articles.len(), 2);
        assert_eq!(articles[0].title, "Mengenal Ownership di Rust");
        assert_eq!(articles[0].href, "https://example.com/posts/ownership");
        assert_eq!(articles[1].title, "Async Tokio Praktis");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 20"]
    fn test_extract_links_from_html() {
        let html = include_str!("../fixtures/sample_page.html");
        let links = extract_links_from_html(html).expect("parsed links");
        assert_eq!(
            links,
            vec![
                "https://example.com/posts/ownership",
                "https://example.com/posts/tokio",
                "https://rust-lang.org",
            ]
        );
    }
}
