use crate::error::AppError;
use crate::models::ScrapedRecord;

/// Parses an HTML document using `css_selector` (default: `article.pulse-item`),
/// extracting `h2` text as `title`, `a[href]` as `link`, and `p` text as `summary`.
pub fn parse_html_document(
    _url: &str,
    _html: &str,
    _css_selector: &str,
) -> Result<Vec<ScrapedRecord>, AppError> {
    let _ = (scraper::Html::parse_document(""), chrono::Utc::now());
    todo!("Day 28: implement parse_html_document using scraper")
}

/// Serializes `records` into RFC-4180 CSV text with headers.
pub fn export_records_to_csv(_records: &[ScrapedRecord]) -> Result<String, AppError> {
    let _ = csv::Writer::from_writer(Vec::<u8>::new());
    todo!("Day 28: implement export_records_to_csv")
}
