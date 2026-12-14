# Day 14: Mini-Project Minggu 2: Modules, Smart Pointers (Box/Rc/RefCell) & Testing

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-14`
- **Estimasi Waktu**: 3.0 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Mini-Project Minggu 2: Modules, Smart Pointers (Box/Rc/RefCell) & Testing** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-14`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Java `package` & Python `__init__.py` | Rust memakai modul eksplisit (`mod models;`, `pub use ...;`). Hal yang tidak ditandai `pub` bersifat private secara default. |
| Referensi objek shared di Python/Java | `Box<T>` menaruh data di heap (mis. tipe rekursif), `Rc<T>` memungkinkan *multiple owners* single-thread, dan `RefCell<T>` memberi *interior mutability* dengan pengecekan borrow di runtime. |

---

## Alokasi Waktu (3.0 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 7 (*Packages, Crates, and Modules*), Bab 11 (*Writing Automated Tests*), dan Bab 15.1–15.5 (*Box, Rc, RefCell*). Cek struktur submodules di `days/day-14/src/` dan `tests/store_integration.rs`.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-14/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `ExprNode::eval(&self) -> i64` menggunakan `Box<ExprNode>` untuk struktur AST rekursif di `src/models.rs`.
2. Lengkapi `SharedLog` di `src/store.rs` menggunakan `Rc<RefCell<Vec<String>>>` sehingga dua handle bisa mencatat ke log bersama.
3. Lengkapi `InMemoryStore` di `src/store.rs` dan fungsi formatter `format_store_report` di `src/exporter.rs`.
4. Jalankan unit tests DAN integration tests (`days/day-14/tests/store_integration.rs`) dengan `cargo test -p day-14 -- --ignored`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan **doc test** (`/// ``` ... ``` `) pada `ExprNode::eval` dan pastikan lulus saat `cargo test -p day-14` dijalankan.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 14 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 14 adalah Mini-Project Minggu 2: Modularisasi, Smart Pointers (`Box`, `Rc`, `RefCell`), dan Integration Testing. Jelaskan kapan kita butuh `Box` vs `Rc<RefCell<T>>`, serta bagaimana Rust memisahkan unit test (`src/`) dan integration test (`tests/`).
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-14

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-14 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-14 --all-targets -- -D warnings
cargo test -p day-14
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 14
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-14/src/lib.rs`
- [ ] Seluruh test Day 14 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-14 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
