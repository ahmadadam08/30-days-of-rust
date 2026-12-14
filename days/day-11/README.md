# Day 11: Generics & Traits (impl Trait, dyn Trait, From/Into, Display)

- **Minggu**: Minggu 2 — Collections, Error, Traits & Iterators
- **Paket Cargo**: `day-11`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Generics & Traits (impl Trait, dyn Trait, From/Into, Display)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-11`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Java `interface` + class inheritance | Rust **tidak punya inheritance antar struct**; seluruh polimorfisme dilakukan lewat `trait` (komposisi) dan default method. |
| Generic `<T extends Comparable<T>>` (Java) | Di Rust ditulis `<T: Ord>` atau `where T: Ord` (*static dispatch* / monomorphization tanpa overhead runtime). Untuk koleksi heterogen dipakai `Box<dyn Trait>` (*dynamic dispatch*). |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: The Rust Book Bab 10.1–10.2 (*Generic Data Types* & *Traits: Defining Shared Behavior*). Video: *Let's Get Rusty — Generics & Traits*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-11/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Implementasikan trait `Exporter<T>` untuk `CsvExporter` dan `JsonLineExporter` pada tipe `MetricItem`.
2. Lengkapi `filter_items<'a, T, F: Filter<T>>(items: &'a [T], filter: &F) -> Vec<&'a T>` dengan generic trait bound.
3. Lengkapi `export_all<T>(items: &[T], exporter: &dyn Exporter<T>) -> Vec<String>` menggunakan dynamic dispatch `&dyn Exporter<T>`.
4. Implementasikan `From<(&str, u64)>` untuk `MetricItem`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan method default `fn format_name(&self) -> &'static str` di trait `Exporter<T>` dan override di salah satu implementasinya.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 11 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 11 membahas Generics & Traits. Jelaskan perbedaan antara static dispatch (`<T: Exporter>` / `impl Exporter`) vs dynamic dispatch (`&dyn Exporter`), serta bagaimana pola `From`/`Into` menggantikan constructor overloading dari Java.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-11

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-11 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-11 --all-targets -- -D warnings
cargo test -p day-11
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 11
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-11/src/lib.rs`
- [ ] Seluruh test Day 11 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-11 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
