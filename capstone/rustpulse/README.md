# RustPulse — Capstone Project (Day 28–30)

**RustPulse** adalah proyek akhir terpadu program *30 Days of Rust* (`ahmadadam08`): sebuah **Concurrent Web Scraper & Data Pipeline** dengan antarmuka **CLI (`clap`)**, persistensi **SQLite (`rusqlite` bundled)**, dan **REST API (`axum 0.8` + `tower-http` + `tracing`)**.

## Struktur Modul

- `src/models.rs` — Model domain (`ScrapedRecord`, `ScrapeRequest`, `ScrapeSummary`, `RecordQuery`, `ExportFormat`)
- `src/error.rs` — Error terpusat `AppError` (`thiserror` + `axum::response::IntoResponse`)
- `src/parser.rs` — Ekstraktor HTML berbasis CSS selector (`scraper`) dan exporter CSV (`csv`)
- `src/scraper_engine.rs` — Mesin scraper konkuren dengan `tokio::sync::Semaphore` & retry
- `src/storage.rs` — Layer persistensi SQLite (`SqliteRepository`)
- `src/api.rs` — Router Axum 0.8 (`GET /health`, `POST /api/scrape`, `GET /api/records`, `GET /api/records/{id}`, `GET /api/export/csv`)
- `src/cli.rs` & `src/main.rs` — CLI (`scrape`, `list`, `export`, `serve`)

## Milestone Verifikasi Harian

```bash
# Cek bantuan CLI kapan saja
cargo run -p rustpulse -- --help

# Day 28: Core Engine (models, error, parser, scraper_engine, storage)
cargo test -p rustpulse --test day28_core -- --ignored

# Day 29: CLI & Axum REST API
cargo test -p rustpulse --test day29_api -- --ignored

# Day 30: End-to-End Pipeline & Export
cargo test -p rustpulse --test day30_e2e -- --ignored
```
