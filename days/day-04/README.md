# Day 04: Borrowing, References (&T, &mut T) & Slices (&str, &[T])

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-04`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Borrowing, References (&T, &mut T) & Slices (&str, &[T])** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-04`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Pass-by-reference mutating list di Python/Java | Di Rust, Anda hanya boleh punya **banyak `&T` (immutable)** ATAU **satu `&mut T` (mutable eksklusif)** dalam satu scope — mencegah *data race* & *ConcurrentModificationException* sejak compile time! |
| `String.substring()` (Java) / slicing `s[0:4]` (Python) | Slice `&str` dan `&[T]` di Rust adalah **zero-copy view** (*fat pointer*: alamat + panjang) ke data asli tanpa mengalokasikan memori baru. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 4.2–4.3 (*References and Borrowing* & *The Slice Type*). Video: *Let's Get Rusty — Borrowing & Slices*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-04/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `first_word(s: &str) -> &str` tanpa alokasi `String` baru (mengembalikan slice sebelum spasi pertama).
2. Lengkapi `normalize_whitespace(s: &str) -> String` yang menggabungkan spasi/tab/newline beruntun menjadi satu spasi tunggal.
3. Lengkapi `redact_secret_in_place(text: &mut String, secret: &str)` yang mengganti semua kemunculan `secret` secara in-place menggunakan `&mut String` dengan `"***"`.
4. Lengkapi `slice_window_sums(nums: &[i32], window: usize) -> Vec<i32>` menggunakan `.windows(window)`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Uji batas aliasing dengan mencoba membuat `&str` dari `String`, lalu memanggil `push_str` sebelum `&str` selesai dipakai; pahami aturan Non-Lexical Lifetimes (NLL).
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 04 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saya masuk ke Hari 4: Borrowing (`&T`, `&mut T`) dan Slices (`&str`, `&[T]`). Jelaskan aturan *Aliasing XOR Mutability* beserta contoh bagaimana Rust mencegah bug seperti `ConcurrentModificationException` di Java. Beri saya 2 latihan mental sebelum saya menulis kode di `days/day-04/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-04

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-04 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-04 --all-targets -- -D warnings
cargo test -p day-04
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 04
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-04/src/lib.rs`
- [ ] Seluruh test Day 04 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-04 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
