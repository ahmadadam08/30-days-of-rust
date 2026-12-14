use clap::{Parser, Subcommand};

/// RustPulse — Concurrent Web Scraper, Storage & REST API CLI.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "rustpulse",
    version,
    about = "Concurrent Web Scraper, SQLite Pipeline & Axum REST API (30 Days of Rust Capstone)"
)]
pub struct RustPulseCli {
    /// Path to SQLite database file
    #[arg(long, default_value = "rustpulse.db", global = true)]
    pub db: String,

    #[command(subcommand)]
    pub command: Commands,
}

/// Supported RustPulse CLI subcommands.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Commands {
    /// Scrape one or more URLs and store extracted items in SQLite
    Scrape {
        /// Target URLs to scrape
        #[arg(required = true)]
        urls: Vec<String>,

        /// CSS selector used to extract items
        #[arg(short, long, default_value = "article.pulse-item")]
        selector: String,

        /// Maximum concurrent workers
        #[arg(short, long, default_value_t = 4)]
        concurrency: usize,
    },
    /// List saved records from SQLite
    List {
        /// Optional search keyword
        #[arg(short, long)]
        query: Option<String>,

        /// Maximum rows to show
        #[arg(short, long, default_value_t = 20)]
        limit: usize,
    },
    /// Export saved records to JSON or CSV
    Export {
        /// Output format: json or csv
        #[arg(short, long, default_value = "csv")]
        format: String,
    },
    /// Start the Axum REST API server
    Serve {
        /// Host address to bind
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        /// TCP port to listen on
        #[arg(short, long, default_value_t = 3000)]
        port: u16,
    },
}
