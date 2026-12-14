# Day 19: Async/Await & Tokio Runtime (spawn, join!, select!, timeout, Semaphore)

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-19`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Async/Await & Tokio Runtime (spawn, join!, select!, timeout, Semaphore)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-19`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `asyncio` & Java `CompletableFuture` | Future di Rust bersifat **lazy** (tidak berjalan sampai di-`.await` atau di-`tokio::spawn`). `tokio::sync::Semaphore` adalah padanan `asyncio.Semaphore` untuk membatasi jumlah request konkuren saat scraping. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Tokio Official Tutorial (*Hello Tokio*, *Spawning*, *Channels*, *Select*). Video: *Let's Get Rusty — Async/Await & Tokio*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-19/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `run_concurrent_tasks(inputs: Vec<u64>) -> Vec<u64>` memakai `tokio::spawn` yang men-double setiap angka.
2. Lengkapi `run_with_timeout(delay_ms: u64, timeout_ms: u64) -> anyhow::Result<&'static str>` menggunakan `tokio::time::timeout`.
3. Lengkapi `bounded_map_async(items: Vec<String>, max_concurrency: usize) -> anyhow::Result<Vec<usize>>` menggunakan `Arc<tokio::sync::Semaphore>` agar maksimal `max_concurrency` task aktif bersamaan.
4. Lengkapi `race_two_tasks(fast_ms: u64, slow_ms: u64) -> &'static str` menggunakan `tokio::select!`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Gunakan `tokio::time::sleep` + `std::sync::atomic::AtomicUsize` di dalam test untuk membuktikan bahwa jumlah task aktif tidak pernah melebihi batas `Semaphore`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 19 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 19 membahas `async/await` & Tokio Runtime. Jelaskan perbedaan `std::thread` (CPU-bound) vs `tokio::spawn` (I/O-bound), mengapa `Future` di Rust lazy, serta cara kerja `Semaphore::acquire_owned` untuk membatasi concurrency scraper.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-19

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-19 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-19 --all-targets -- -D warnings
cargo test -p day-19
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 19
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-19/src/lib.rs`
- [ ] Seluruh test Day 19 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-19 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
