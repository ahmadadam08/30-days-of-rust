# Day 29: Capstone Hari 2: Antarmuka CLI (clap) & REST API (axum) RustPulse

- **Minggu**: Capstone — RustPulse (Concurrent Scraper + CLI + Axum API)
- **Paket Cargo**: `rustpulse`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Menghubungkan Core Engine `RustPulse` ke subcommand CLI `clap`: `scrape`, `list`, `export`, dan `serve`.
- Membangun REST API Axum 0.8 (`GET /health`, `POST /api/scrape`, `GET /api/records`, `GET /api/records/{id}`, `GET /api/export/csv`).
- Menambahkan `TraceLayer`, `CorsLayer`, dan eksekusi DB aman di atas `tokio::task::spawn_blocking`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python Click + FastAPI / Java CLI + Spring Boot dalam satu binary | Rust mengizinkan satu crate (`rustpulse`) memiliki library (`lib.rs`) sekaligus binary CLI/Server (`main.rs`) yang sangat cepat dijalankan di produksi maupun container. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Review catatan Day 15 (`clap`), Day 22–25 (`axum 0.8`, `State`, `IntoResponse`, `tracing`, `tower-http`). Cek `capstone/rustpulse/tests/day29_api.rs`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `capstone/rustpulse/src/` dan kerjakan tugas berikut secara berurutan:

1. Buka `capstone/rustpulse/src/api.rs` dan lengkapi semua handler + `build_router(state: ApiState) -> Router` lengkap dengan `TraceLayer` & `CorsLayer`.
2. Buka `capstone/rustpulse/src/cli.rs` dan `src/main.rs` lalu sambungkan aksi untuk subcommand `Scrape`, `List`, `Export`, dan `Serve`.
3. Jalankan `cargo test -p rustpulse --test day29_api -- --ignored` hingga seluruh test CLI & REST API lulus, lalu hapus `#[ignore]`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan query filter `?q=...&limit=...` di endpoint `GET /api/records` agar client dapat memfilter hasil scrape secara langsung.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 29 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 29 adalah Capstone Hari 2: membangun antarmuka CLI (`clap`) dan REST API (`axum 0.8`) untuk `RustPulse`! Jelaskan alur request dari `POST /api/scrape` -> `parser`/`scraper_engine` -> `storage` via `spawn_blocking` -> JSON response, lalu bantu review `api.rs` dan `main.rs` saya.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p rustpulse -- --help

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p rustpulse --test day29_api -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p rustpulse --all-targets -- -D warnings
cargo test -p rustpulse
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 29
- [ ] Mengimplementasikan semua fungsi/modul target pada `capstone/rustpulse/src/`
- [ ] Seluruh test Day 29 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p rustpulse --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
