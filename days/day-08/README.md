# Day 08: Collections: Vec, UTF-8 String, HashMap (Entry API) & HashSet

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-08`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Collections: Vec, UTF-8 String, HashMap (Entry API) & HashSet** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-08`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `dict.setdefault()` / `collections.Counter` | Rust memakai **Entry API**: `*counts.entry(key).or_insert(0) += 1;` untuk menghindari double lookup. |
| Indexing `s[0]` pada Python `str` / Java `charAt()` | `String` di Rust wajib valid UTF-8 sehingga tidak mendukung `s[0]`; gunakan `.chars()` atau `.bytes()` secara eksplisit. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 8 (*Common Collections*). Video: *Let's Get Rusty — Common Collections in Rust*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-08/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `word_frequency(text: &str) -> HashMap<String, usize>` memakai Entry API.
2. Lengkapi `deduplicate_urls(urls: &[&str]) -> Vec<String>` menjaga urutan kemunculan pertama sambil memanfaatkan `HashSet`.
3. Lengkapi `invert_tag_index(doc_tags: &HashMap<String, Vec<String>>) -> HashMap<String, Vec<String>>` (tag -> daftar dokumen terurut).
4. Lengkapi `merge_counts(base: &mut HashMap<String, usize>, delta: &HashMap<String, usize>)`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Gunakan `BTreeMap` sebagai pengganti `HashMap` di satu fungsi helper baru agar hasil key otomatis terurut saat dicetak.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 08 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 8 membahas `Vec`, UTF-8 `String`, `HashMap` (Entry API), dan `HashSet`. Jelaskan mengapa `s[0]` dilarang pada `String` di Rust, lalu bantu saya merancang `deduplicate_urls` yang tetap mempertahankan urutan asli (order-preserving).
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-08

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-08 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-08 --all-targets -- -D warnings
cargo test -p day-08
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 08
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-08/src/lib.rs`
- [ ] Seluruh test Day 08 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-08 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
