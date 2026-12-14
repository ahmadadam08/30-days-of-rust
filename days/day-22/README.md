# Day 22: Pengantar Axum 0.8: Routing (/{id}), Extractors & Testing oneshot

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-22`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Pengantar Axum 0.8: Routing (/{id}), Extractors & Testing oneshot** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-22`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python FastAPI / Java Spring Boot `@RestController` | Axum membangun router dengan komposisi tipe dan *extractors* (`Path<u64>`, `Query<ListQuery>`, `Json<T>`). **Catatan Axum 0.8**: parameter path memakai sintaks `/{id}`, bukan `/:id`. |
| TestClient FastAPI / MockMvc | Dengan `tower::ServiceExt::oneshot`, Anda bisa menguji seluruh `Router` Axum langsung di memori tanpa membuka port TCP! |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `axum` 0.8 (*Routing*, *Extractors*, *Testing*). Video: *Jeremy Chone — Rust Axum Full Course* (bagian awal Routing & Extractors).
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-22/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `build_router() -> Router` dengan route: `GET /health`, `GET /items`, `GET /items/{id}`, dan `POST /items`.
2. Lengkapi handler `get_item(Path(id): Path<u64>)` dan `list_items(Query(q): Query<ListQuery>)`.
3. Lengkapi `create_item(Json(payload): Json<CreateItem>) -> (StatusCode, Json<Item>)` mengembalikan status `201 CREATED`.
4. Verifikasi semua endpoint in-process memakai `tower::ServiceExt::oneshot` di unit test.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Jalankan server Axum lokal di `main.rs` pada port `127.0.0.1:3000` dengan `tokio::net::TcpListener` dan uji dengan `curl`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 22 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 22 masuk Minggu 4: Backend REST API dengan **Axum 0.8**! Jelaskan cara kerja *Extractors* di Axum, mengapa urutan parameter extractor di handler penting (extractor body seperti `Json` harus paling akhir), serta cara menulis test tanpa server TCP menggunakan `tower::ServiceExt::oneshot`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-22

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-22 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-22 --all-targets -- -D warnings
cargo test -p day-22
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 22
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-22/src/lib.rs`
- [ ] Seluruh test Day 22 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-22 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
