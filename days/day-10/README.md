# Day 10: Error Handling Produksi: thiserror (Library) & anyhow (App/CLI)

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-10`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Error Handling Produksi: thiserror (Library) & anyhow (App/CLI)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-10`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Custom Exception hierarchy di Java | `thiserror` menghasilkan `Display`, `Error`, dan `From` secara otomatis dengan macro `#[derive(Error)]` — cocok untuk crate **library**. |
| Catch-all `Exception` + logging konteks di Python | `anyhow::Result<T>` dengan `.context("gagal membaca file X")` cocok untuk lapisan **aplikasi/CLI** agar pesan error punya stack konteks yang jelas. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi resmi `thiserror` dan `anyhow` di docs.rs. Video: *Let's Get Rusty — Rust Error Handling Best Practices (thiserror & anyhow)*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-10/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Tambahkan atribut `#[error(...)]` dan `#[from]` pada `PipelineError`.
2. Lengkapi `validate_url(raw: &str) -> Result<(), PipelineError>` (wajib diawali `http://` atau `https://`, tanpa spasi).
3. Lengkapi `parse_record_strict(line: &str) -> Result<(String, u64), PipelineError>` (format `url|count`, gunakan `validate_url` dan parsing `u64`).
4. Lengkapi `run_pipeline_step(raw: &str) -> anyhow::Result<u64>` yang menjumlahkan count semua baris dan menempelkan `.with_context(...)` untuk nomor baris yang gagal.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Uji output pesan error `anyhow` dengan `{:#}` (alternate debug format) di `main.rs` untuk melihat error chain dari akar hingga konteks paling luar.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 10 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 10 membahas aturan emas ekosistem Rust: `thiserror` untuk library dan `anyhow` untuk aplikasi/CLI. Jelaskan perbedaan keduanya, lalu bantu saya menyusun pesan error terstruktur pada `PipelineError` di `days/day-10/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-10

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-10 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-10 --all-targets -- -D warnings
cargo test -p day-10
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 10
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-10/src/lib.rs`
- [ ] Seluruh test Day 10 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-10 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
