# Day 01: Toolchain Rust, Variabel, Mutability, Shadowing, Tipe Dasar & Fungsi

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-01`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Toolchain Rust, Variabel, Mutability, Shadowing, Tipe Dasar & Fungsi** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-01`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| `final` (Java) / konvensi UPPERCASE (Python) | `let x = 5;` bersifat **immutable secara default**; gunakan `let mut x` hanya bila nilainya memang berubah. |
| Re-assignment dinamis di Python | **Shadowing** (`let x = x.len();`) memungkinkan Anda memakai ulang nama variabel dengan tipe berbeda secara aman saat compile. |
| `return val;` eksplisit di Java & Python | Ekspresi di baris akhir blok/fungsi tanpa titik koma (`;`) otomatis menjadi nilai kembalian (*expression-based language*). |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 1, Bab 2, dan Bab 3.1–3.3 (*Variables, Data Types, Functions*). Video: *Let's Get Rusty — The Rust Lang Book Episodes 1–3*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-01/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `celsius_to_fahrenheit(c: f64) -> f64` menggunakan ekspresi tanpa `return`.
2. Lengkapi `parse_grade(score: u8) -> &'static str` (A: 90–100, B: 80–89, C: 70–79, D: 60–69, E: <60, atau "Invalid" jika >100).
3. Lengkapi `summarize_scores(scores: &[u32; 4]) -> (u32, f64)` yang mengembalikan `(total, rata_rata)` dengan konversi tipe eksplisit (`as f64`).

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan fungsi `is_leap_year(year: u32) -> bool` beserta unit test-nya di `src/lib.rs`, lalu coba lihat pesan error compiler bila Anda lupa `mut` saat memodifikasi variabel.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 01 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saya sedang belajar Rust Hari 1 (Toolchain, Variabel, Shadowing, Tipe Dasar & Fungsi) dengan latar belakang Java dan Python. Jelaskan secara ringkas perbedaan `let`, `mut`, `const`, dan shadowing dibanding variabel di Java/Python, beri saya 3 soal mini sebelum coding, lalu bantu review kode saya di `days/day-01/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-01

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-01 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-01 --all-targets -- -D warnings
cargo test -p day-01
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 01
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-01/src/lib.rs`
- [ ] Seluruh test Day 01 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-01 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
