# Day 27: End-to-End Integration Testing, Clippy Strict Audit & Optimasi (Cow, with_capacity)

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-27`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **End-to-End Integration Testing, Clippy Strict Audit & Optimasi (Cow, with_capacity)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-27`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Optimasi performa & audit kualitas kode | Rust memberi `Cow<'a, str>` (*Copy-on-Write*) untuk menghindari alokasi `String` ketika input sudah bersih, serta `Vec::with_capacity` untuk mencegah realokasi berulang sebelum masuk Capstone. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: *The Rust Performance Book* (bagian Allocations & Iterators) dan dokumentasi `std::borrow::Cow`. Cek juga `days/day-27/tests/api_integration.rs`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-27/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `normalize_slug_cow(input: &str) -> Cow<'_, str>` yang mengembalikan `Cow::Borrowed` jika `input` sudah lowercase tanpa spasi/simbol aneh, dan `Cow::Owned` hanya jika perlu dibersihkan.
2. Lengkapi `collect_clean_titles(raw_titles: &[&str]) -> Vec<String>` dengan pre-alokasi `Vec::with_capacity`.
3. Lengkapi `AppServer::new_in_memory()` dan `router(&self) -> Router` (endpoint `/articles` GET & POST), lalu luluskan `tests/api_integration.rs` + audit `cargo clippy -p day-27 --all-targets -- -W clippy::pedantic`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Uji bahwa `normalize_slug_cow("rust-axum")` benar-benar `matches!(..., Cow::Borrowed(_))` tanpa alokasi heap tambahan.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 27 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 27 adalah persiapan akhir sebelum Capstone: Integration Testing, Clippy Strict Audit, dan Optimasi Alokasi (`Cow<'a, str>` & `with_capacity`). Jelaskan cara kerja `Cow` (*Clone-on-Write*) dengan contoh konkret kapan ia menghemat alokasi heap di parser/API.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-27

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-27 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-27 --all-targets -- -D warnings
cargo test -p day-27
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 27
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-27/src/lib.rs`
- [ ] Seluruh test Day 27 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-27 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
