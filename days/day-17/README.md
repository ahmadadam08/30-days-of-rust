# Day 17: Pemrosesan CSV Cepat & Paralel dengan csv + rayon (par_iter)

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-17`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Pemrosesan CSV Cepat & Paralel dengan csv + rayon (par_iter)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-17`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `csv` / `pandas.groupby()` (single-core Python GIL) | Dengan `csv` + `serde`, baris langsung di-deserialize ke struct ter-typing ketat; dengan `rayon`, cukup ganti `.iter()` menjadi `.par_iter()` untuk memakai semua core CPU! |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi crate `csv` (Cookbook) dan `rayon` (`ParallelIterator`). Gunakan fixture `days/day-17/fixtures/sales.csv`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-17/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `parse_sales_csv(raw: &str) -> anyhow::Result<Vec<SaleRecord>>` menggunakan `csv::Reader::from_reader`.
2. Lengkapi `aggregate_sales_parallel(records: &[SaleRecord]) -> Vec<CategorySummary>` memakai `rayon` (`par_iter`, `fold`/`reduce`) dan urutkan hasil berdasarkan `category` alfabetis.
3. Lengkapi `write_summary_csv(summaries: &[CategorySummary]) -> anyhow::Result<String>` menggunakan `csv::Writer::from_writer(Vec::new())`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Uji kecepatan `.iter()` vs `.par_iter()` di `main.rs` dengan menduplikasi baris `fixtures/sales.csv` menjadi 100.000 baris di memori.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 17 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 17 membahas `csv` + `rayon` sebagai alternatif cepat Python/Pandas untuk data tabular. Jelaskan pola `par_iter().fold(...).reduce(...)` di `rayon` dan mengapa `rayon` aman dari data race saat agregasi paralel.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-17

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-17 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-17 --all-targets -- -D warnings
cargo test -p day-17
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 17
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-17/src/lib.rs`
- [ ] Seluruh test Day 17 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-17 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
