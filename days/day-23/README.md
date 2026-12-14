# Day 23: Shared State (State<AppState>), Arc<RwLock> & Custom ApiError (IntoResponse)

- **Minggu**: Minggu 4 — Backend REST API, SQLite & Production Readiness
- **Paket Cargo**: `day-23`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **Shared State (State<AppState>), Arc<RwLock> & Custom ApiError (IntoResponse)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-23`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Spring Boot `@Service` + `@ControllerAdvice` / FastAPI `Depends` | Di Axum, shared state dibagikan via `.with_state(state)` dengan tipe yang `Clone` (seperti `Arc<RwLock<...>>`), sedangkan error handler terpusat cukup mengimplementasikan trait `IntoResponse` pada `ApiError`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `axum` (*Sharing state with handlers* & *Error handling*). Video: *Jeremy Chone — Axum State & Error Handling*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-23/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Implementasikan `IntoResponse` untuk `ApiError` agar mengembalikan status HTTP sesuai (`404`, `400`) dan body JSON `{"error": "..."}`.
2. Lengkapi `AppState` dengan `Arc<RwLock<StoreInner>>`.
3. Lengkapi CRUD `build_router(state: AppState) -> Router`: `POST /items`, `GET /items`, `GET /items/{id}`, dan `DELETE /items/{id}`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan endpoint `PUT /items/{id}` untuk memperbarui judul/isi item beserta validasi string kosong (`400 Bad Request`).
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 23 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 23 membahas `State<AppState>` (`Arc<RwLock<...>>`) dan custom `ApiError` (`IntoResponse`) di Axum. Jelaskan mengapa `tokio::sync::RwLock` vs `std::sync::RwLock` punya aturan masing-masing (tidak menahan lock melintasi `.await` bila memakai `std::sync::RwLock`), dan review desain `IntoResponse` saya.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-23

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-23 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-23 --all-targets -- -D warnings
cargo test -p day-23
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 23
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-23/src/lib.rs`
- [ ] Seluruh test Day 23 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-23 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
