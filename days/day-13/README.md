# Day 13: Closures (Fn/FnMut/FnOnce), Iterators & Zero-Cost Abstractions

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-13`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Closures (Fn/FnMut/FnOnce), Iterators & Zero-Cost Abstractions** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-13`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python list comprehension `[x.title for x in items if x.active]` | Di Rust ditulis `items.iter().filter(|r| r.active).map(|r| r.title.as_str()).collect()`, dan **lazy** serta dikompilasi secepat loop `for` manual (*zero-cost abstraction*). |
| Java `Stream.collect(Collectors.groupingBy(...))` | Iterator Rust juga punya `.fold(...)` dan `.collect::<Result<Vec<_>, _>>()` yang otomatis short-circuit jika ada error. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 13 (*Functional Language Features: Iterators and Closures*). Video: *Let's Get Rusty — Closures & Iterators*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-13/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `active_titles(records: &[Record]) -> Vec<&str>` menggunakan iterator chain tanpa loop eksplisit.
2. Lengkapi `total_score_by_category(records: &[Record], category: &str) -> u64` dengan `.filter().map().sum()`.
3. Lengkapi `parse_all_valid_ints(inputs: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError>` memanfaatkan `.collect::<Result<Vec<_>, _>>()`.
4. Implementasikan trait `Iterator` untuk `BatchCounter` yang menghasilkan rentang batch `(start, end)` inklusif/eksklusif hingga `total`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Bandingkan kecepatan & keterbacaan `.iter()` vs `.into_iter()` vs `.iter_mut()` dan implementasikan `apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 13 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 13 membahas Closures (`Fn`, `FnMut`, `FnOnce`) dan Iterator. Jelaskan bagaimana compiler Rust memilih antara `Fn`, `FnMut`, dan `FnOnce` secara otomatis dari cara closure menangkap variabel, serta trik `.collect::<Result<Vec<_>, _>>()` yang sangat berguna saat parsing data.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-13

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-13 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-13 --all-targets -- -D warnings
cargo test -p day-13
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 13
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-13/src/lib.rs`
- [ ] Seluruh test Day 13 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-13 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
