# Day 26: Background Jobs & Pipeline Scraper -> SQLite -> REST API

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-26`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Background Jobs & Pipeline Scraper -> SQLite -> REST API** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-26`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python Celery/BackgroundTasks / Java `@Async` | Di Rust, Anda cukup memicu background job ringan lewat `tokio::spawn` atau `tokio::sync::mpsc` worker loop, memperbarui status job di shared state, lalu menyimpan hasil parse HTML ke SQLite. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Tokio Channels (`mpsc`) + Axum Background Tasks pattern.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-26/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `JobManager` (`new_in_memory`, `enqueue_html_job`, `get_job`, `list_records`) yang langsung mem-spawn worker Tokio untuk mem-parse HTML dengan `scraper` dan menyimpannya ke `rusqlite`.
2. Lengkapi `build_job_router(manager: JobManager) -> Router` dengan endpoint `POST /jobs` (mengembalikan `202 ACCEPTED` + `job_id`), `GET /jobs/{id}`, dan `GET /records`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan mekanisme wait/retry singkat di test atau channel notifikasi selesai agar UI/client bisa memantau transisi `Queued -> Running -> Completed`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 26 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 26 menyambungkan seluruh alur: Axum menerima request job -> `tokio::spawn` memproses HTML via `scraper` -> hasil disimpan ke SQLite (`rusqlite`). Bantu saya merancang arsitektur `JobManager` agar state status job tetap konsisten dan bebas deadlock.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-26

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-26 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-26 --all-targets -- -D warnings
cargo test -p day-26
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 26
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-26/src/lib.rs`
- [ ] Seluruh test Day 26 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-26 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
