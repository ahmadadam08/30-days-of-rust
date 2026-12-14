# Day 02: Control Flow (if expression, loop, while, for) & match Dasar

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-02`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Control Flow (if expression, loop, while, for) & match Dasar** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-02`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Ternary `a ? b : c` (Java) / `a if cond else b` (Python) | Di Rust cukup `let label = if ok { "ya" } else { "tidak" };` karena `if` adalah ekspresi. |
| `switch` (Java) / `match-case` (Python 3.10+) | `match` di Rust wajib **exhaustive** (semua kemungkinan nilai harus ditangani) dan bisa memakai range seperti `200..=299`. |
| `while True:` (Python) | `loop { ... break value; }` adalah loop tak hingga resmi Rust yang bahkan dapat mengembalikan nilai lewat `break`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 3.5 (*Control Flow*) & Bab 6.2 (*The match Control Flow Construct*). Video: *Let's Get Rusty — Control Flow & Pattern Matching*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-02/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `classify_http_status(code: u16) -> &'static str` menggunakan `match` range (`200..=299` → "Success", `300..=399` → "Redirect", `400..=499` → "Client Error", `500..=599` → "Server Error", lainnya → "Unknown").
2. Lengkapi `fizzbuzz_range(n: u32) -> Vec<String>` menggunakan `for i in 1..=n` dan tuple match `(i % 3, i % 5)`.
3. Lengkapi `first_multiple_above(min: u32, factor: u32) -> Option<u32>` menggunakan `loop` (kembalikan `None` bila `factor == 0`).
4. Lengkapi `compute_stats(nums: &[i32]) -> Option<(i32, i32, i64)>` yang mengembalikan `(min, max, sum)`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Ubah implementasi `first_multiple_above` menjadi versi ekspresi `loop` yang langsung mengembalikan nilai lewat `break Some(candidate);`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 02 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saya masuk ke Rust Hari 2 (Control Flow & `match` dasar). Jelaskan kapan sebaiknya memakai `loop` vs `while` vs `for`, bagaimana `match` range bekerja, dan tantang saya membandingkan `switch` Java dengan `match` Rust sebelum saya mengisi `days/day-02/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-02

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-02 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-02 --all-targets -- -D warnings
cargo test -p day-02
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 02
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-02/src/lib.rs`
- [ ] Seluruh test Day 02 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-02 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
