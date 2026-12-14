use clap::{Args, Parser, Subcommand};

/// Top-level CLI definition for Day 15 exercises.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "day15-cli", version, about = "Practice CLI with clap derive")]
pub struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

/// Supported CLI subcommands.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Commands {
    /// Fetch one or more URLs with bounded concurrency
    Fetch(FetchArgs),
    /// Parse a local HTML file with a CSS selector
    Parse {
        #[arg(short, long)]
        file: String,
        #[arg(short, long, default_value = "article")]
        selector: String,
    },
    /// Export records into JSON or CSV format
    Export {
        #[arg(short, long, default_value = "json")]
        format: String,
    },
}

/// Arguments for the `fetch` subcommand.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct FetchArgs {
    /// Target URLs to fetch
    #[arg(required = true)]
    pub urls: Vec<String>,

    /// Maximum concurrent workers (1..=64)
    #[arg(short, long, default_value_t = 4)]
    pub concurrency: usize,
}

/// Validates that a concurrency string is an integer in `1..=64`.
pub fn validate_concurrency(_raw: &str) -> Result<usize, String> {
    todo!("Day 15: implement validate_concurrency")
}

/// Parses an argument slice (including binary name at index 0) into `Cli`.
pub fn parse_cli_from(_args: &[&str]) -> anyhow::Result<Cli> {
    todo!("Day 15: implement parse_cli_from via Cli::try_parse_from")
}

/// Produces a human-readable summary of the parsed `Cli` command.
pub fn describe_cli_action(_cli: &Cli) -> String {
    todo!("Day 15: implement describe_cli_action")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_15_ready() {
        let parsed = Cli::try_parse_from(["day15-cli", "export", "--format", "csv"]);
        assert!(parsed.is_ok());
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 15"]
    fn test_validate_concurrency() {
        assert_eq!(validate_concurrency("8"), Ok(8));
        assert!(validate_concurrency("0").is_err());
        assert!(validate_concurrency("100").is_err());
        assert!(validate_concurrency("abc").is_err());
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 15"]
    fn test_parse_cli_from_fetch() {
        let cli = parse_cli_from(&[
            "day15-cli",
            "--verbose",
            "fetch",
            "https://example.com",
            "https://rust-lang.org",
            "--concurrency",
            "8",
        ])
        .expect("valid fetch args");
        assert!(cli.verbose);
        let desc = describe_cli_action(&cli);
        assert!(desc.contains("2"));
        assert!(desc.contains("8"));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 15"]
    fn test_parse_cli_from_parse_defaults() {
        let cli = parse_cli_from(&["day15-cli", "parse", "--file", "page.html"])
            .expect("valid parse args");
        assert_eq!(
            cli.command,
            Commands::Parse {
                file: String::from("page.html"),
                selector: String::from("article"),
            }
        );
    }
}
