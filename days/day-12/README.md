# Day 12: Lifetimes ('a, Elision Rules, Struct Lifetimes & 'static)

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-12`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Lifetimes ('a, Elision Rules, Struct Lifetimes & 'static)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-12`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Konsep baru (tidak ada di Java/Python) | Lifetime `'a` **tidak memanjangkan umur variabel**; ia hanya memberi tahu compiler hubungan durasi hidup antara referensi input dan output agar *dangling pointer* mustahil terjadi. |
| Kapan pilih `&'a str` vs `String`? | Jika struct hanya meminjam sementara dalam scope pendek (zero-copy parser), gunakan `&'a str`; jika struct perlu disimpan lama atau dikirim antar-thread/Tokio task, pilih owned `String`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 10.3 (*Validating References with Lifetimes*). Video: *Jon Gjengset — Crust of Rust: Lifetime Annotations* (30 menit pertama).
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-12/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `longest_str<'a>(x: &'a str, y: &'a str) -> &'a str`.
2. Lengkapi method pada `TextWindow<'a>` (`new`, `preview`, `contains`) yang menyimpan slice referensi `&'a str` tanpa copy.
3. Lengkapi `extract_header_value<'a>(headers: &'a str, key: &str) -> Option<&'a str>` (perhatikan mengapa `key` tidak harus punya lifetime `'a`!).
4. Lengkapi `find_first_tag_inner<'a>(html: &'a str, tag: &str) -> Option<&'a str>` untuk mengekstrak isi tag `<tag>...</tag>` secara zero-copy.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Uji lifetime struct dengan mencoba mengembalikan `TextWindow<'a>` dari fungsi yang membuat `String` lokal di dalamnya; amati pesan error compiler.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 12 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 12 membahas Lifetimes (`'a`, elision rules, struct lifetimes, `'static`). Jelaskan 3 Lifetime Elision Rules dengan bahasa sederhana, dan mengapa di `extract_header_value<'a>(headers: &'a str, key: &str) -> Option<&'a str>`, parameter `key` boleh punya lifetime berbeda dari output.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-12

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-12 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-12 --all-targets -- -D warnings
cargo test -p day-12
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 12
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-12/src/lib.rs`
- [ ] Seluruh test Day 12 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-12 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
