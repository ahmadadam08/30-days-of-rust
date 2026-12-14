use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use tokio::sync::Semaphore;

use crate::error::AppError;
use crate::models::{RawPageInput, ScrapedRecord};

/// Configuration for the concurrent async scraper engine.
#[derive(Debug, Clone)]
pub struct ScraperConfig {
    pub max_concurrency: usize,
    pub max_retries: usize,
    pub timeout: Duration,
    pub user_agent: String,
}

impl Default for ScraperConfig {
    fn default() -> Self {
        Self {
            max_concurrency: 4,
            max_retries: 2,
            timeout: Duration::from_secs(10),
            user_agent: String::from(
                "RustPulse/0.1 (+https://github.com/ahmadadam08/30-days-of-rust)",
            ),
        }
    }
}

/// Concurrent scraper engine bounded by a `tokio::sync::Semaphore`.
#[derive(Debug, Clone)]
pub struct ScraperEngine {
    pub config: ScraperConfig,
    pub client: Client,
    pub semaphore: Arc<Semaphore>,
}

impl ScraperEngine {
    /// Builds a `ScraperEngine` with a configured `reqwest::Client` and semaphore permits.
    pub fn new(config: ScraperConfig) -> Result<Self, AppError> {
        let permits = config.max_concurrency.max(1);
        let client = Client::builder()
            .timeout(config.timeout)
            .user_agent(config.user_agent.clone())
            .build()?;
        Ok(Self {
            config,
            client,
            semaphore: Arc::new(Semaphore::new(permits)),
        })
    }

    /// Concurrently parses inline `(source_url, html)` pages bounded by `self.semaphore`.
    pub async fn scrape_raw_pages(
        &self,
        _pages: Vec<RawPageInput>,
        _selector: &str,
    ) -> Result<Vec<ScrapedRecord>, AppError> {
        todo!("Day 28: implement ScraperEngine::scrape_raw_pages with Semaphore")
    }

    /// Concurrently fetches and parses live HTTP(S) URLs with retry and bounded concurrency.
    pub async fn scrape_urls(
        &self,
        _urls: Vec<String>,
        _selector: &str,
    ) -> Result<(Vec<ScrapedRecord>, Vec<String>), AppError> {
        todo!("Day 28: implement ScraperEngine::scrape_urls with retry & Semaphore")
    }
}
