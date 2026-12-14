/// Represents lifecycle events produced by a web scraper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScraperEvent {
    Started {
        url: String,
    },
    Fetched {
        url: String,
        status: u16,
        bytes: usize,
    },
    Failed {
        url: String,
        reason: String,
    },
    Finished,
}

/// Parsed CLI-like text commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Scrape { url: String },
    Export { format: String },
    Quit,
    Unknown(String),
}

/// Extracts the host/domain portion from an `http://` or `https://` URL.
pub fn extract_domain(_url: &str) -> Option<&str> {
    todo!("Day 06: implement extract_domain returning Option<&str>")
}

/// Parses a single-line command string into a `Command` enum.
pub fn parse_command(_input: &str) -> Command {
    todo!("Day 06: implement parse_command")
}

/// Formats a `ScraperEvent` into a descriptive human-readable message.
pub fn describe_event(_event: &ScraperEvent) -> String {
    todo!("Day 06: implement describe_event with match")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_06_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-06");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 06"]
    fn test_extract_domain() {
        assert_eq!(
            extract_domain("https://docs.rs/tokio/latest"),
            Some("docs.rs")
        );
        assert_eq!(
            extract_domain("http://localhost:8080/health"),
            Some("localhost")
        );
        assert_eq!(extract_domain("ftp://example.com"), None);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 06"]
    fn test_parse_command() {
        assert_eq!(
            parse_command("scrape https://example.com"),
            Command::Scrape {
                url: String::from("https://example.com")
            }
        );
        assert_eq!(
            parse_command("export csv"),
            Command::Export {
                format: String::from("csv")
            }
        );
        assert_eq!(parse_command("quit"), Command::Quit);
        assert_eq!(
            parse_command("ping"),
            Command::Unknown(String::from("ping"))
        );
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 06"]
    fn test_describe_event() {
        let ev = ScraperEvent::Fetched {
            url: String::from("https://example.com"),
            status: 502,
            bytes: 120,
        };
        let desc = describe_event(&ev);
        assert!(desc.contains("502"));
        assert!(desc.to_lowercase().contains("server"));
    }
}
