use std::collections::HashMap;

/// Severity level of a log entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

/// Structured representation of one log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub timestamp: String,
    pub message: String,
}

/// Aggregated statistics for a log file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogSummary {
    pub total_lines: usize,
    pub info_count: usize,
    pub warn_count: usize,
    pub error_count: usize,
}

/// Parses a line formatted as `[INFO] 2026-12-14T10:00:00Z - message text`.
pub fn parse_log_line(_line: &str) -> Option<LogEntry> {
    todo!("Day 07: implement parse_log_line")
}

/// Filters log entries matching `level` without cloning each `LogEntry`.
pub fn filter_by_level(_entries: &[LogEntry], _level: LogLevel) -> Vec<&LogEntry> {
    todo!("Day 07: implement filter_by_level")
}

/// Counts case-insensitive alphanumeric word frequencies, sorted by count desc then word asc.
pub fn count_word_frequencies(_text: &str) -> Vec<(String, usize)> {
    let _unused_type_hint: Option<HashMap<String, usize>> = None;
    todo!("Day 07: implement count_word_frequencies")
}

/// Parses every valid line in `raw` and returns a `LogSummary`.
pub fn analyze_log_text(_raw: &str) -> LogSummary {
    todo!("Day 07: implement analyze_log_text")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_07_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-07");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 07"]
    fn test_parse_log_line() {
        let entry = parse_log_line("[ERROR] 2026-12-14T10:01:00Z - timeout fetching url")
            .expect("valid log line");
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.timestamp, "2026-12-14T10:01:00Z");
        assert_eq!(entry.message, "timeout fetching url");
        assert_eq!(parse_log_line("malformed line"), None);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 07"]
    fn test_analyze_and_filter_log() {
        let raw = include_str!("../fixtures/sample.log");
        let summary = analyze_log_text(raw);
        assert_eq!(summary.total_lines, 6);
        assert_eq!(summary.info_count, 3);
        assert_eq!(summary.warn_count, 1);
        assert_eq!(summary.error_count, 2);

        let entries: Vec<LogEntry> = raw.lines().filter_map(parse_log_line).collect();
        let errors = filter_by_level(&entries, LogLevel::Error);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 07"]
    fn test_count_word_frequencies() {
        let freq = count_word_frequencies("Rust is fast, rust is safe!");
        assert_eq!(freq[0], (String::from("is"), 2));
        assert_eq!(freq[1], (String::from("rust"), 2));
    }
}
