# Day 07: Mini-Project Minggu 1: CLI Text & Log Analyzer (Pure std)

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-07`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Mini-Project Minggu 1: CLI Text & Log Analyzer (Pure std)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-07`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Skrip Python `sys.argv` + `open().readlines()` | Di Rust kita memakai `std::env::args()`, `std::fs::read_to_string()`, `struct`/`enum`, dan slice borrowing untuk memproses log dengan alokasi minimal. |
| Struktur `LogParser` Java | Kita menggabungkan seluruh konsep Minggu 1 (Ownership, Borrowing, Struct, Enum, Option, Pattern Matching) dalam 1 mini-project CLI fungsional. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 12.1–12.3 (*An I/O Project: Building a Command Line Program*). Cek file sampel `days/day-07/fixtures/sample.log`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-07/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `parse_log_line(line: &str) -> Option<LogEntry>` untuk format `[LEVEL] timestamp - message` (contoh: `[ERROR] 2026-12-14T10:00:00Z - connection timeout`).
2. Lengkapi `filter_by_level<'a>(entries: &'a [LogEntry], level: LogLevel) -> Vec<&'a LogEntry>`.
3. Lengkapi `count_word_frequencies(text: &str) -> Vec<(String, usize)>` (urutkan menurun berdasarkan frekuensi, lalu alfabetis saat seri).
4. Lengkapi `analyze_log_text(raw: &str) -> LogSummary` dan hubungkan ke `src/main.rs` agar bisa dijalankan terhadap `days/day-07/fixtures/sample.log`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan opsi CLI `--level ERROR` di `main.rs` menggunakan `std::env::args()` untuk memfilter dan mencetak hanya baris log level tertentu.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 07 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saatnya Mini-Project Minggu 1 (Day 07): CLI Text & Log Analyzer murni `std`! Sebelum saya menulis kode, bantu saya merancang alur parsing baris `[LEVEL] timestamp - message` yang bersih dengan `split_once`, dan bagaimana mengurutkan frekuensi kata di Rust dengan `sort_by`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-07

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-07 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-07 --all-targets -- -D warnings
cargo test -p day-07
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 07
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-07/src/lib.rs`
- [ ] Seluruh test Day 07 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-07 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
