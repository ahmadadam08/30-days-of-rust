# Day 28: Capstone Hari 1: Arsitektur & Core Engine RustPulse

- **Minggu**: Capstone — RustPulse (Concurrent Scraper + CLI + Axum API)
- **Paket Cargo**: `rustpulse`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Merancang struktur data domain `RustPulse` (`ScrapedRecord`, `ScrapeRequest`, `ScrapeSummary`, `RecordQuery`, `ExportFormat`).
- Membangun error terpusat `AppError` yang siap dipakai baik di CLI maupun di Axum REST API (`IntoResponse`).
- Mengimplementasikan parser HTML deterministik berbasis CSS selector (`scraper`) serta exporter CSV.
- Mengimplementasikan `ScraperEngine` dengan batas concurrency `tokio::sync::Semaphore` dan mekanisme retry.
- Mengimplementasikan layer persistensi SQLite (`SqliteRepository`) mendukung file DB maupun `:memory:` untuk testing.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Layanan Python `requests` + `BeautifulSoup` + `sqlite3` / Java Service Layer | Di `capstone/rustpulse/src/`, setiap tanggung jawab dipisahkan ke modul murni (`models.rs`, `error.rs`, `parser.rs`, `scraper_engine.rs`, `storage.rs`) yang saling berkomunikasi lewat tipe `Result<T, AppError>` tanpa *null* maupun *exception* tersembunyi. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Review ulang catatan Day 10 (`thiserror`), Day 17 (`csv`), Day 19 (`Semaphore`), Day 20 (`reqwest` + `scraper`), dan Day 24 (`rusqlite`). Periksa file test `capstone/rustpulse/tests/day28_core.rs` dan fixture `capstone/rustpulse/fixtures/sample_feed.html`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `capstone/rustpulse/src/` dan kerjakan tugas berikut secara berurutan:

1. Buka `capstone/rustpulse/src/error.rs` dan lengkapi `IntoResponse` untuk `AppError`.
2. Buka `capstone/rustpulse/src/parser.rs` dan lengkapi `parse_html_document` serta `export_records_to_csv`.
3. Buka `capstone/rustpulse/src/scraper_engine.rs` dan lengkapi `ScraperEngine::scrape_raw_pages` (dengan `Semaphore`) serta `ScraperEngine::scrape_urls` (dengan retry).
4. Buka `capstone/rustpulse/src/storage.rs` dan lengkapi `init_schema`, `save_records`, `list_records`, `get_record_by_id`, dan `count_records`.
5. Luluskan semua test di `capstone/rustpulse/tests/day28_core.rs` dan hapus atribut `#[ignore]`-nya.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan deduplikasi URL/title di `storage.rs` (`INSERT OR IGNORE` atau upsert) sehingga menjalankan ulang scrape pada halaman yang sama tidak menggandakan baris.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 28 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 28 adalah Capstone Hari 1: Core Engine `RustPulse`! Bantu saya meninjau modul `models.rs`, `error.rs`, `parser.rs`, `scraper_engine.rs`, dan `storage.rs` di `capstone/rustpulse/src/`, lalu bimbing saya menyelesaikan test di `tests/day28_core.rs` satu per satu.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p rustpulse -- --help

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p rustpulse --test day28_core -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p rustpulse --all-targets -- -D warnings
cargo test -p rustpulse
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 28
- [ ] Mengimplementasikan semua fungsi/modul target pada `capstone/rustpulse/src/`
- [ ] Seluruh test Day 28 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p rustpulse --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
