# Day 03: Ownership & Move Semantics (Move, Copy, Clone, Stack vs Heap)

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-03`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Ownership & Move Semantics (Move, Copy, Clone, Stack vs Heap)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-03`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Referensi objek di Java & Python (GC / ref-counting) | Di Java/Python dua variabel menunjuk objek heap yang sama; di Rust, meng-assign `String` atau `Vec` **memindahkan (move)** kepemilikan sehingga variabel lama tidak valid lagi. |
| Primitif `int`/`double` di Java | Tipe berukuran tetap di stack (`i32`, `bool`, `char`, `f64`) mengimplementasikan trait `Copy` sehingga tetap tersalin otomatis tanpa `move`. |
| `copy.deepcopy()` (Python) | Di Rust, duplikasi heap dilakukan secara eksplisit dengan `.clone()`, membuat biaya memori selalu terlihat jelas. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 4.1 (*What Is Ownership?*). Video: *No Boilerplate — Rust Ownership* / *Let's Get Rusty — Ownership*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-03/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `take_and_return_length(text: String) -> (String, usize)` yang menerima ownership `String`, menghitung panjang byte-nya, dan mengembalikan kepemilikan kembali ke pemanggil.
2. Lengkapi `append_suffix(mut base: String, suffix: &str) -> String` dengan memodifikasi `base` milik sendiri dan mengembalikannya.
3. Lengkapi `clone_and_uppercase(original: &String) -> (String, String)` yang mengembalikan `(original_clone, uppercase_version)` tanpa memindahkan `original`.
4. Lengkapi `split_first_word_owned(sentence: String) -> (String, String)` yang memecah kata pertama dan sisa kalimat menjadi dua `String` baru.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Buat skenario kecil di `main.rs` di mana Anda sengaja memindahkan `String` ke fungsi lain lalu mencoba memakainya lagi; baca pesan error `borrow of moved value: ...` dari `rustc`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 03 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari ini saya belajar Ownership & Move Semantics (Day 03). Karena terbiasa dengan Garbage Collector di Java dan Python, bantu saya memahami 3 aturan Ownership, perbedaan Move vs Copy vs Clone, dan jelaskan mengapa pola mengembalikan ownership seperti di `take_and_return_length` akhirnya digantikan oleh Borrowing di Hari 4.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-03

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-03 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-03 --all-targets -- -D warnings
cargo test -p day-03
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 03
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-03/src/lib.rs`
- [ ] Seluruh test Day 03 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-03 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
