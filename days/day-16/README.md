# Day 16: JSON Serialization & Deserialization dengan serde & serde_json

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-16`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **JSON Serialization & Deserialization dengan serde & serde_json** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-16`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `pydantic` / `json.loads` & Java Jackson | `serde` menghasilkan serializer/deserializer *zero-overhead* saat compile time memakai `#[derive(Serialize, Deserialize)]`. |
| Polymorphic JSON API | Atribut `#[serde(tag = "type", rename_all = "snake_case")]` pada enum Rust memetakan JSON bertipe diskriminator secara otomatis dan type-safe. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi resmi `serde.rs` (Attributes & Enum representations) dan `serde_json`. Video: *Let's Get Rusty — Serde in Rust*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-16/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi fungsi `parse_item_json(raw: &str) -> Result<NormalizedItem, JsonError>` yang membaca `RawItem` (dengan field opsional/rename) lalu menormalkannya menjadi `NormalizedItem`.
2. Lengkapi `parse_event(raw: &str) -> Result<EventPayload, JsonError>` untuk internally-tagged enum JSON.
3. Lengkapi `extract_nested_title(raw: &str) -> Result<Option<String>, JsonError>` memakai `serde_json::Value` pointer/indexing.
4. Lengkapi `to_pretty_json<T: Serialize>(value: &T) -> Result<String, JsonError>`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan custom `#[serde(default)]` atau `#[serde(skip_serializing_if = "Vec::is_empty")]` lalu verifikasi output JSON-nya.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 16 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 16 membahas `serde` dan `serde_json`. Jelaskan bagaimana atribut `#[serde(rename = ...)]`, `#[serde(default)]`, dan `#[serde(tag = ...)]` bekerja, serta kapan kita memilih strongly-typed struct vs `serde_json::Value` seperti dict di Python.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-16

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-16 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-16 --all-targets -- -D warnings
cargo test -p day-16
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 16
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-16/src/lib.rs`
- [ ] Seluruh test Day 16 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-16 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
