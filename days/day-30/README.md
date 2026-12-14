# Day 30: Capstone Hari 3: Verifikasi E2E, Dokumentasi Portfolio & Refleksi 30 Hari

- **Minggu**: Capstone — RustPulse (Concurrent Scraper + CLI + Axum API)
- **Paket Cargo**: `rustpulse`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Memverifikasi alur penuh End-to-End: Parse HTML -> Simpan ke SQLite -> Query via Axum API -> Export CSV.
- Memastikan seluruh workspace (`day-01` s/d `day-27` + `rustpulse`) lolos `cargo fmt --check`, `cargo clippy -- -D warnings`, dan `cargo test --workspace`.
- Menulis dokumentasi portofolio `capstone/rustpulse/README.md` lengkap dengan arsitektur, contoh perintah CLI, contoh `curl`, dan catatan benchmark.
- Melakukan refleksi belajar 30 hari dan merencanakan langkah lanjutan di ekosistem Rust.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Rilis aplikasi siap portofolio di GitHub publik | Sebuah proyek portofolio Rust yang meyakinkan bukan hanya jalan di komputer sendiri, tetapi punya test E2E deterministik, nol warning Clippy, CI GitHub Actions hijau, dan dokumentasi penggunaan yang rapi. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: *The Cargo Book* (Publishing/Packaging & Workspaces) dan review seluruh `PROGRESS_TRACKER.csv` Anda dari Day 01 hingga Day 30.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `capstone/rustpulse/src/` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi & luluskan `capstone/rustpulse/tests/day30_e2e.rs` (`cargo test -p rustpulse --test day30_e2e -- --ignored`) lalu hapus atribut `#[ignore]`.
2. Jalankan audit kualitas menyeluruh pada seluruh repositori: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, dan `cargo test --workspace`.
3. Lengkapi `capstone/rustpulse/README.md` dengan hasil uji nyata (`curl` / CLI output) dan update semua baris `PROGRESS_TRACKER.csv` menjadi `Completed`.
4. Tulis ringkasan refleksi 30 hari: konsep Rust paling menantang, perubahan cara berpikir Anda sebagai developer Java/Python, dan proyek Rust berikutnya.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan `Dockerfile` multi-stage atau benchmark sederhana (`std::time::Instant`) membandingkan kecepatan parsing/export `RustPulse` vs skrip Python Anda sebelumnya!
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 30 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Selamat Hari 30! Saya menyelesaikan Capstone `RustPulse` dan perjalanan 30 Days of Rust. Bantu saya mereview kode akhir `capstone/rustpulse`, memperbaiki potensi warning `cargo clippy -- -W clippy::pedantic`, menyusun README portofolio yang kuat untuk rekruter/komunitas GitHub, dan merangkum peta belajar Rust tingkat lanjut (macro, unsafe/FFI, atau distributed systems).
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p rustpulse -- --help

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p rustpulse --test day30_e2e -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p rustpulse --all-targets -- -D warnings
cargo test -p rustpulse
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 30
- [ ] Mengimplementasikan semua fungsi/modul target pada `capstone/rustpulse/src/`
- [ ] Seluruh test Day 30 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p rustpulse --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
