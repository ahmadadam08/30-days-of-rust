use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error returned by Day 16 JSON helpers.
#[derive(Debug, Error)]
pub enum JsonError {
    #[error("JSON parse/serialize error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Raw external API payload with camelCase or optional fields.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawItem {
    pub item_id: u64,
    pub headline: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub score: Option<f64>,
}

/// Cleaned internal domain item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NormalizedItem {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
    pub score: f64,
}

/// Internally-tagged event payload (`{"type": "page_fetched", ...}`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventPayload {
    PageFetched { url: String, status: u16 },
    ParseFailed { url: String, reason: String },
}

/// Parses `raw` as `RawItem` and normalizes trimmed title, lowercase tags, and default score `0.0`.
pub fn parse_item_json(_raw: &str) -> Result<NormalizedItem, JsonError> {
    todo!("Day 16: implement parse_item_json")
}

/// Parses an internally-tagged `EventPayload`.
pub fn parse_event(_raw: &str) -> Result<EventPayload, JsonError> {
    todo!("Day 16: implement parse_event")
}

/// Navigates dynamic JSON (`data.article.title`) using `serde_json::Value`.
pub fn extract_nested_title(_raw: &str) -> Result<Option<String>, JsonError> {
    todo!("Day 16: implement extract_nested_title")
}

/// Serializes any `Serialize` value to pretty JSON string.
pub fn to_pretty_json<T: Serialize>(_value: &T) -> Result<String, JsonError> {
    todo!("Day 16: implement to_pretty_json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_16_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-16");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 16"]
    fn test_parse_item_json() {
        let raw = r#"{"itemId": 7, "headline": "  Rust Serde ", "tags": ["Rust", "JSON"]}"#;
        let item = parse_item_json(raw).expect("valid raw item");
        assert_eq!(
            item,
            NormalizedItem {
                id: 7,
                title: String::from("Rust Serde"),
                tags: vec![String::from("rust"), String::from("json")],
                score: 0.0,
            }
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 16"]
    fn test_parse_tagged_event() {
        let raw = r#"{"type":"page_fetched","url":"https://rust-lang.org","status":200}"#;
        let ev = parse_event(raw).expect("valid event");
        assert_eq!(
            ev,
            EventPayload::PageFetched {
                url: String::from("https://rust-lang.org"),
                status: 200,
            }
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 16"]
    fn test_extract_nested_title_and_pretty() {
        let raw = r#"{"data":{"article":{"title":"Axum 0.8"}}}"#;
        assert_eq!(
            extract_nested_title(raw).unwrap(),
            Some(String::from("Axum 0.8"))
        );
        let json = to_pretty_json(&EventPayload::ParseFailed {
            url: String::from("https://bad.local"),
            reason: String::from("timeout"),
        })
        .unwrap();
        assert!(json.contains("parse_failed"));
    }
}
