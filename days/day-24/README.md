# Day 24: Persistensi SQLite dengan rusqlite (bundled) & spawn_blocking

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-24`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Persistensi SQLite dengan rusqlite (bundled) & spawn_blocking** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-24`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `sqlite3` / Java JDBC | `rusqlite` dengan fitur `bundled` mengkompilasi SQLite C langsung ke binary Anda (nol setup OS!). Karena driver `rusqlite` bersifat sinkron (blocking), di aplikasi Tokio async kita membungkus panggilan DB dengan `tokio::task::spawn_blocking`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `rusqlite` (`Connection`, `params!`, `query_map`) dan Tokio docs (*Bridging with sync code / spawn_blocking*).
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-24/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `SqliteStore::open_in_memory()` dan `init_schema()` untuk membuat tabel `records`.
2. Lengkapi `insert_record(&self, item: &NewRecord) -> Result<RecordRow, StoreError>` memakai parameterized query.
3. Lengkapi `get_record(&self, id: i64)`, `list_records(&self)`, dan `search_records(&self, keyword: &str)`.
4. Lengkapi wrapper asinkron `insert_record_async(&self, item: NewRecord) -> Result<RecordRow, StoreError>` memakai `tokio::task::spawn_blocking`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan index SQL `CREATE INDEX IF NOT EXISTS idx_records_title ON records(title)` dan transaksi batch (`conn.unchecked_transaction()` / `conn.transaction()`).
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 24 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 24 membahas persistensi SQLite dengan `rusqlite` (bundled) dan `tokio::task::spawn_blocking`. Jelaskan mengapa operasi DB blocking tidak boleh langsung dipanggil di atas worker thread Tokio tanpa `spawn_blocking`, lalu review desain `SqliteStore` saya.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-24

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-24 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-24 --all-targets -- -D warnings
cargo test -p day-24
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 24
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-24/src/lib.rs`
- [ ] Seluruh test Day 24 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-24 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
