# Day 21: Mini-Project Minggu 3: Concurrent Async Web Scraper CLI

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-21`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Mini-Project Minggu 3: Concurrent Async Web Scraper CLI** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-21`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Skrip Python scraping batch + export CSV/JSON | Mini-Project W3 menyatukan `clap` + `tokio::Semaphore` + `reqwest` + `scraper` + `serde_json` + `csv` + `chrono` menjadi fondasi langsung sebelum Capstone `RustPulse`. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Review ulang catatan Day 15–20. Gunakan `days/day-21/fixtures/catalog.html` untuk menguji parsing dan batch concurrency secara deterministik tanpa koneksi internet.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-21/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `parse_page_html(url: &str, html: &str) -> anyhow::Result<ScrapedPage>` mengambil `<title>`, jumlah `<a>`, dan daftar heading `h2`.
2. Lengkapi `scrape_html_batch_bounded(pages: Vec<(String, String)>, max_concurrency: usize) -> anyhow::Result<Vec<ScrapedPage>>` memakai `tokio::sync::Semaphore`.
3. Lengkapi `export_pages_json(pages: &[ScrapedPage]) -> anyhow::Result<String>` dan `export_pages_csv(pages: &[ScrapedPage]) -> anyhow::Result<String>`.
4. Hubungkan `ScraperCli` di `main.rs` agar bisa membaca file HTML lokal atau daftar URL dan mencetak JSON/CSV.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan field timestamp `Utc::now()` dari `chrono` dan opsi `--format csv|json` di `main.rs`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 21 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saatnya Mini-Project Minggu 3 (Day 21): Concurrent Async Web Scraper CLI! Bantu saya menyambungkan `clap` + `tokio::Semaphore` + `scraper` + `serde_json`/`csv` di `days/day-21/src/lib.rs`, dan review error handling serta test async-nya.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-21

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-21 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-21 --all-targets -- -D warnings
cargo test -p day-21
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 21
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-21/src/lib.rs`
- [ ] Seluruh test Day 21 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-21 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
