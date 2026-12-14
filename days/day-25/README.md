# Day 25: Observability & Middleware: tracing, tracing-subscriber & tower-http

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-25`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Observability & Middleware: tracing, tracing-subscriber & tower-http** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-25`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `logging` / Java SLF4J + Spring Interceptor | `tracing` mencatat *structured spans & events* (cocok untuk async karena span melacak request lintas `.await`!), sementara `tower-http` menyediakan middleware `TraceLayer` dan `CorsLayer` siap pakai. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `tracing`, `tracing-subscriber` (`EnvFilter`), dan `tower-http` (`TraceLayer`, `CorsLayer`). Video: *Jeremy Chone — Rust Tracing & Axum Middleware*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-25/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `ServerConfig::from_pairs(pairs: &[(&str, &str)]) -> Result<Self, String>` untuk membaca `HOST`, `PORT`, dan `LOG_LEVEL` dengan fallback default aman (tanpa memodifikasi env proses secara global!).
2. Lengkapi `init_tracing(default_filter: &str)` memakai `tracing_subscriber::fmt()` dan `EnvFilter` (`try_init().ok()` agar idempotent saat test).
3. Lengkapi `build_instrumented_router(service_name: &str) -> Router` dengan endpoint `GET /health` + `TraceLayer::new_for_http()` + `CorsLayer::permissive()`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan custom header `x-service-name` atau `tracing::info!(...)` terstruktur dengan field key-value di dalam handler `/health`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 25 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 25 membahas observability (`tracing` + `tracing-subscriber`) dan middleware (`tower-http`). Jelaskan mengapa di Rust asinkron kita memakai `tracing` (span + event) alih-alih `log` biasa, serta mengapa kita menguji `ServerConfig` lewat slice pasangan key-value (bukan `env::set_var` yang unsafe di Rust Edition 2024).
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-25

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-25 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-25 --all-targets -- -D warnings
cargo test -p day-25
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 25
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-25/src/lib.rs`
- [ ] Seluruh test Day 25 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-25 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
