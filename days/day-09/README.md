# Day 09: Error Handling: Result<T, E>, Operator ?, Combinators & Custom Error

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-09`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Error Handling: Result<T, E>, Operator ?, Combinators & Custom Error** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-09`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| `try / catch` (Java) & `try / except` (Python) | Rust membedakan panic (`panic!`, bug fatal) dan error terpulihkan (`Result<T, E>`). Operator `?` otomatis mengembalikan `Err` ke pemanggil seperti propagasi exception yang eksplisit. |
| Checked Exception Java | Mirip filosofinya agar error tidak tertelan diam-diam, tetapi jauh lebih ringkas lewat `?`, `.map_err()`, dan `.ok_or(...)`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 9 (*Error Handling*). Video: *Let's Get Rusty — Error Handling in Rust*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-09/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Implementasikan `fmt::Display` dan `std::error::Error` untuk enum `ConfigError`.
2. Lengkapi `validate_port(raw: &str) -> Result<u16, ConfigError>` (tolak port `0` atau bukan angka).
3. Lengkapi `parse_config_line(line: &str) -> Result<(String, String), ConfigError>` (format `KEY=VALUE`, trim spasi, tolak key kosong).
4. Lengkapi `parse_config(raw: &str) -> Result<AppConfig, ConfigError>` memakai `?` dan `validate_port`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Konversikan `ParseIntError` menggunakan `impl From<std::num::ParseIntError> for ConfigError` agar operator `?` langsung bekerja tanpa `.map_err(...)`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 09 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 9 membahas `Result<T, E>`, operator `?`, dan Custom Error tanpa crate eksternal. Jelaskan kapan boleh memakai `.unwrap()`/`expect()` (hanya test/prototipe/invariant) vs kapan wajib `Result`, lalu bantu saya mengimplementasikan `ConfigError` di `days/day-09/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-09

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-09 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-09 --all-targets -- -D warnings
cargo test -p day-09
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 09
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-09/src/lib.rs`
- [ ] Seluruh test Day 09 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-09 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
