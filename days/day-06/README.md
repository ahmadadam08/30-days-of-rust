# Day 06: Enums dengan Payload, Option<T>, if let, let else & Pattern Guards

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-06`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Enums dengan Payload, Option<T>, if let, let else & Pattern Guards** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-06`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| `null` (Java) / `None` (Python) | Rust tidak punya `null`! Nilai opsional dimodelkan sebagai `Option<T>` (`Some(T)` atau `None`), sehingga `NullPointerException` dicegah di level tipe. |
| `enum` Java sederhana | Enum Rust adalah **Algebraic Data Types (Tagged Unions)**: tiap varian dapat menyimpan payload data berbeda, seperti `Failed { status: u16, reason: String }`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 6 (*Enums and Pattern Matching*) & Bab 19.3 (Pattern Syntax). Video: *Let's Get Rusty — Enums and Pattern Matching*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-06/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `extract_domain(url: &str) -> Option<&str>` menggunakan `strip_prefix` dan `split` (menangani `http://` dan `https://`, buang path & port).
2. Lengkapi `parse_command(input: &str) -> Command` (`"scrape <url>"`, `"export <fmt>"`, `"quit"`, atau `Command::Unknown(String)`).
3. Lengkapi `describe_event(event: &ScraperEvent) -> String` dengan `match` dan pattern guard (misal status `>= 500` diberi label server error).

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Gunakan sintaks modern `let Some(domain) = extract_domain(url) else { return ... };` di fungsi helper baru untuk validasi domain whitelist.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 06 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 6 membahas Enum dengan payload, `Option<T>`, `if let`, dan `let ... else`. Jelaskan mengapa Rust menyingkirkan `null` dan bagaimana `Option<T>` serta enum payload membuat state machine scraper jauh lebih aman dibanding di Java/Python.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-06

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-06 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-06 --all-targets -- -D warnings
cargo test -p day-06
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 06
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-06/src/lib.rs`
- [ ] Seluruh test Day 06 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-06 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
