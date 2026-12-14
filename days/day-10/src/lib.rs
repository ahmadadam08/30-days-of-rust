use anyhow::Context;
use thiserror::Error;

/// Structured domain error for a scraping/ingestion library.
#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("invalid URL '{0}': must start with http:// or https:// and contain no whitespace")]
    InvalidUrl(String),

    #[error("malformed record line: '{0}'")]
    MalformedLine(String),

    #[error("invalid count value: {0}")]
    InvalidCount(#[from] std::num::ParseIntError),
}

/// Validates that `raw` is a syntactically acceptable HTTP(S) URL.
pub fn validate_url(_raw: &str) -> Result<(), PipelineError> {
    todo!("Day 10: implement validate_url")
}

/// Parses a strict `url|count` record line into `(url, count)`.
pub fn parse_record_strict(_line: &str) -> Result<(String, u64), PipelineError> {
    todo!("Day 10: implement parse_record_strict")
}

/// Processes multi-line records and returns the sum of counts with contextual `anyhow` errors.
pub fn run_pipeline_step(_raw: &str) -> anyhow::Result<u64> {
    let _ = Ok::<(), PipelineError>(()).with_context(|| "hint");
    todo!("Day 10: implement run_pipeline_step using anyhow::Context")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_10_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-10");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 10"]
    fn test_validate_url() {
        assert!(validate_url("https://rust-lang.org").is_ok());
        assert!(matches!(
            validate_url("ftp://bad.org"),
            Err(PipelineError::InvalidUrl(_))
        ));
        assert!(matches!(
            validate_url("https://bad url.com"),
            Err(PipelineError::InvalidUrl(_))
        ));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 10"]
    fn test_parse_record_strict() {
        assert_eq!(
            parse_record_strict("https://example.com|42").unwrap(),
            (String::from("https://example.com"), 42)
        );
        assert!(matches!(
            parse_record_strict("https://example.com|not_a_number"),
            Err(PipelineError::InvalidCount(_))
        ));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 10"]
    fn test_run_pipeline_step_with_context() {
        let ok = run_pipeline_step(
            "https://a.com|10
https://b.com|15
",
        )
        .unwrap();
        assert_eq!(ok, 25);

        let err = run_pipeline_step(
            "https://a.com|10
bad_row
",
        )
        .unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("line 2"));
    }
}
