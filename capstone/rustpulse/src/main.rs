use clap::Parser;
use rustpulse::cli::{Commands, RustPulseCli};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = RustPulseCli::parse();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init()
        .ok();

    match cli.command {
        Commands::Scrape {
            urls,
            selector,
            concurrency,
        } => {
            println!(
                "RustPulse scrape (db: {}, urls: {}, selector: '{}', concurrency: {}) — lengkapi implementasi di Day 28-29!",
                cli.db,
                urls.len(),
                selector,
                concurrency
            );
        }
        Commands::List { query, limit } => {
            println!(
                "RustPulse list (db: {}, query: {:?}, limit: {}) — lengkapi implementasi di Day 29!",
                cli.db, query, limit
            );
        }
        Commands::Export { format } => {
            println!(
                "RustPulse export (db: {}, format: {}) — lengkapi implementasi di Day 29!",
                cli.db, format
            );
        }
        Commands::Serve { host, port } => {
            println!(
                "RustPulse serve ({host}:{port}, db: {}) — lengkapi implementasi Axum server di Day 29!",
                cli.db
            );
        }
    }

    Ok(())
}
