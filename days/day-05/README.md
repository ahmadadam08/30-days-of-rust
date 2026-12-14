# Day 05: Structs, impl Methods, Associated Functions & Derive Macros

- **Minggu**: Minggu 1 — Fondasi Bahasa & Ownership
- **Paket Cargo**: `day-05`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Structs, impl Methods, Associated Functions & Derive Macros** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-05`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Java `class` + constructor + getters/setters | Rust memisahkan **data** (`struct`) dan **perilaku** (`impl Block`). Constructor konvensional berupa *associated function* `pub fn new(...) -> Self`. |
| Python `@dataclass` | `#[derive(Debug, Clone, PartialEq, Eq)]` otomatis menghasilkan `toString`, equality, dan `.clone()` saat compile time tanpa refleksi runtime. |
| `this` (Java) / `self` (Python) | Rust mewajibkan Anda eksplisit memilih `&self` (read-only), `&mut self` (ubah field), atau `self` (konsumsi struct). |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 5 (*Using Structs to Structure Related Data*). Video: *Let's Get Rusty — Structs in Rust*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-05/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `Article::new(title: impl Into<String>, author: impl Into<String>) -> Self` dengan `published = false` dan `tags = Vec::new()`.
2. Lengkapi method `summary(&self) -> String` (format `"<title> by <author> [published|draft]"`).
3. Lengkapi method `add_tag(&mut self, tag: &str)` yang menormalkan tag menjadi lowercase dan mencegah duplikasi.
4. Lengkapi `publish(&mut self)` dan `is_published(&self) -> bool`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Buat Tuple Struct `Slug(String)` dengan constructor yang membersihkan karakter non-alfanumerik menjadi tanda hubung `-`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 05 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Saya masuk Hari 5: Structs, `impl`, dan `#[derive(...)]`. Bandingkan desain `class` di Java dan `@dataclass` di Python dengan `struct` + `impl` di Rust, termasuk perbedaan `&self`, `&mut self`, dan `self`. Setelah itu review rancangan struct `Article` di `days/day-05/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-05

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-05 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-05 --all-targets -- -D warnings
cargo test -p day-05
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 05
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-05/src/lib.rs`
- [ ] Seluruh test Day 05 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-05 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
