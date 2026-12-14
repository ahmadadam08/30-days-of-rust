# Day 18: Multithreading & Fearless Concurrency (std::thread, mpsc, Arc<Mutex<T>>)

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-18`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Multithreading & Fearless Concurrency (std::thread, mpsc, Arc<Mutex<T>>)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-18`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `threading` (terbatas GIL) & Java `synchronized`/`BlockingQueue` | Rust **tidak punya GIL**! Compiler memakai trait `Send` dan `Sync` untuk menjamin data yang dibagikan lintas thread dengan `Arc<Mutex<T>>` atau dikirim lewat `mpsc::channel` bebas dari *data race*. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 16 (*Fearless Concurrency*). Video: *Let's Get Rusty — Fearless Concurrency in Rust*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-18/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `parallel_word_count(chunks: &[&str]) -> usize` dengan `std::thread::scope` (atau `thread::spawn` dengan data owned).
2. Lengkapi `process_batches_with_channels(inputs: Vec<String>) -> Vec<usize>` menggunakan `std::sync::mpsc` di mana beberapa worker thread mengirim panjang tiap string ke receiver.
3. Lengkapi `ConcurrentCounter` yang membungkus `Arc<Mutex<usize>>` (`new`, `increment`, `value`).

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Coba kirim `Rc<i32>` ke `std::thread::spawn` untuk melihat compiler menolak secara langsung karena `Rc` tidak mengimplementasikan `Send`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 18 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 18 membahas Fearless Concurrency (`std::thread`, `mpsc`, `Arc<Mutex<T>>`). Jelaskan arti marker trait `Send` dan `Sync`, mengapa `Rc` tidak boleh menyeberang thread sedangkan `Arc` boleh, dan kapan `std::thread::scope` lebih praktis daripada `Arc`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-18

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-18 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-18 --all-targets -- -D warnings
cargo test -p day-18
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 18
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-18/src/lib.rs`
- [ ] Seluruh test Day 18 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-18 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
