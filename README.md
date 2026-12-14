# 30 Days of Rust (`ahmadadam08`)

Program belajar bahasa pemrograman **Rust selama 30 hari** secara intensif (**2–3 jam/hari**) dari nol hingga membangun proyek portofolio **`RustPulse`** (Concurrent Web Scraper + CLI + REST API Axum + SQLite).

Kurikulum ini dirancang khusus untuk menjembatani latar belakang **Java** dan **Python** menuju mental model Rust yang idiomatik: *ownership*, *borrowing*, *lifetimes*, *traits*, *fearless concurrency*, pengolahan data paralel, web scraping asinkron, dan backend REST API modern.

---

## Target Kompetensi 30 Hari

1. **Minggu 1 (Day 01–07) — Fondasi & Ownership**: Sintaks dasar, *control flow*, *ownership*, *borrowing*, slices, structs, enums (`Option`), hingga CLI Text & Log Analyzer (`std` murni).
2. **Minggu 2 (Day 08–14) — Abstraksi & Ekosistem Inti**: Collections (`Vec`, `HashMap`, `HashSet`), `Result`/`thiserror`/`anyhow`, generics & traits, lifetimes, closures & iterators, modularisasi & smart pointers (`Box`/`Rc`/`RefCell`).
3. **Minggu 3 (Day 15–21) — Rust sebagai Alternatif Cepat Python**: CLI profesional (`clap`), JSON (`serde`), CSV paralel (`csv` + `rayon`), multithreading tanpa GIL, runtime asinkron (`tokio`), dan web scraping (`reqwest` + `scraper`).
4. **Minggu 4 (Day 22–27) — Backend REST API & Production Readiness**: REST API dengan **Axum 0.8**, state terkelola (`Arc<RwLock<...>>`), SQLite (`rusqlite` bundled), observability (`tracing` + `tower-http`), background jobs, serta integration testing & strict Clippy audit.
5. **Capstone (Day 28–30) — `RustPulse`**: Concurrent Web Scraper & Data Pipeline (CLI + REST API Axum + SQLite + Export CSV/JSON).

---

## Persiapan Lingkungan Lokal

Pastikan toolchain Rust terbaru sudah terpasang melalui `rustup`:

```bash
# 1. Install rustup (Linux / macOS)
curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh

# 2. Verifikasi versi compiler & tools (minimal Rust 1.89 untuk edition 2024)
rustc --version
cargo --version
cargo clippy --version
rustfmt --version

# 3. Clone repositori dan cek seluruh workspace
git clone https://github.com/ahmadadam08/30-days-of-rust.git
cd 30-days-of-rust
cargo test --workspace
```

**Rekomendasi Editor**:
- **VS Code** dengan ekstensi `rust-analyzer` (`rust-lang.rust-analyzer`), `Even Better TOML`, dan `Error Lens`.
- Atau **RustRover** (gratis untuk penggunaan non-komersial/belajar).

---

## Cara Kerja Harian (Ritme 2–3 Jam)

Setiap folder harian (`days/day-01` s/d `days/day-30`) mengikuti alur belajar yang konsisten:

1. **Sesi 1 — Materi & Video (35–45 menit)**:
   Baca panduan `days/day-XX/README.md`, pahami jembatan konsep Java/Python → Rust, baca bab *The Rust Book* terkait, dan tonton 1 video kurasi.
2. **Sesi 2 — Praktik Coding & Test (75–100 menit)**:
   - Jalankan crate hari ini: `cargo run -p day-XX`
   - Buka `days/day-XX/src/lib.rs` (atau modul di `capstone/rustpulse/src/` untuk Day 28–30) dan lengkapi fungsi yang bertanda `todo!()`.
   - Jalankan test latihan harian yang awalnya bertanda `#[ignore]`:
     ```bash
     cargo test -p day-XX -- --ignored
     ```
   - Setelah implementasi Anda lulus, **hapus atribut `#[ignore = "..."]`** di file test crate tersebut agar test ikut berjalan otomatis di `cargo test --workspace` dan GitHub Actions CI!
3. **Sesi 3 — Bonus Challenge, Audit & Commit (20–35 menit)**:
   ```bash
   cargo fmt --all -- --check
   cargo clippy -p day-XX --all-targets -- -D warnings
   cargo test -p day-XX
   ```
   Perbarui status harian Anda di [PROGRESS_TRACKER.csv](PROGRESS_TRACKER.csv), lalu `git commit` dan `git push`.

> **Kenapa unit test latihan diberi `#[ignore]` di awal?**
> Agar `cargo test --workspace` dan **GitHub Actions CI langsung hijau** sejak hari pertama (setiap crate memiliki 1 *smoke test* aktif), sambil memberi Anda target TDD yang jelas setiap hari.

---

## Daftar Kurikulum 30 Hari

| Hari | Minggu | Package | Topik Utama | Panduan | Status |
| :---: | :---: | --- | --- | --- | :---: |
| 01 | W1 | `day-01` | Toolchain, Variabel, Shadowing, Tipe Dasar & Fungsi | [Day 01](days/day-01/README.md) | ⬜ |
| 02 | W1 | `day-02` | Control Flow (`if`, `loop`, `while`, `for`) & `match` | [Day 02](days/day-02/README.md) | ⬜ |
| 03 | W1 | `day-03` | Ownership & Move Semantics (`Move`, `Copy`, `Clone`) | [Day 03](days/day-03/README.md) | ⬜ |
| 04 | W1 | `day-04` | Borrowing, References (`&T`, `&mut T`) & Slices | [Day 04](days/day-04/README.md) | ⬜ |
| 05 | W1 | `day-05` | Structs, `impl` Methods & `#[derive(...)]` | [Day 05](days/day-05/README.md) | ⬜ |
| 06 | W1 | `day-06` | Enums dengan Payload, `Option<T>`, `if let` & `let else` | [Day 06](days/day-06/README.md) | ⬜ |
| 07 | W1 | `day-07` | **Mini-Project W1**: CLI Text & Log Analyzer (`std`) | [Day 07](days/day-07/README.md) | ⬜ |
| 08 | W2 | `day-08` | Collections: `Vec`, UTF-8 `String`, `HashMap`, `HashSet` | [Day 08](days/day-08/README.md) | ⬜ |
| 09 | W2 | `day-09` | Error Handling: `Result<T, E>`, `?` & Custom Error | [Day 09](days/day-09/README.md) | ⬜ |
| 10 | W2 | `day-10` | Error Handling Produksi: `thiserror` & `anyhow` | [Day 10](days/day-10/README.md) | ⬜ |
| 11 | W2 | `day-11` | Generics & Traits (`impl Trait`, `dyn Trait`, `From`/`Into`) | [Day 11](days/day-11/README.md) | ⬜ |
| 12 | W2 | `day-12` | Lifetimes (`'a`, Elision Rules, Struct Lifetimes) | [Day 12](days/day-12/README.md) | ⬜ |
| 13 | W2 | `day-13` | Closures (`Fn`/`FnMut`/`FnOnce`) & Iterators | [Day 13](days/day-13/README.md) | ⬜ |
| 14 | W2 | `day-14` | **Mini-Project W2**: Modules, Smart Pointers & Testing | [Day 14](days/day-14/README.md) | ⬜ |
| 15 | W3 | `day-15` | CLI Profesional dengan `clap` (`Derive`, Subcommands) | [Day 15](days/day-15/README.md) | ⬜ |
| 16 | W3 | `day-16` | JSON Serialization & Deserialization (`serde` & `serde_json`) | [Day 16](days/day-16/README.md) | ⬜ |
| 17 | W3 | `day-17` | Pemrosesan CSV Cepat & Paralel (`csv` + `rayon`) | [Day 17](days/day-17/README.md) | ⬜ |
| 18 | W3 | `day-18` | Multithreading & Fearless Concurrency (`thread`, `mpsc`, `Arc<Mutex>`) | [Day 18](days/day-18/README.md) | ⬜ |
| 19 | W3 | `day-19` | Async/Await & Tokio (`spawn`, `join!`, `select!`, `Semaphore`) | [Day 19](days/day-19/README.md) | ⬜ |
| 20 | W3 | `day-20` | HTTP Client (`reqwest`) & HTML Parsing (`scraper`) | [Day 20](days/day-20/README.md) | ⬜ |
| 21 | W3 | `day-21` | **Mini-Project W3**: Concurrent Async Web Scraper CLI | [Day 21](days/day-21/README.md) | ⬜ |
| 22 | W4 | `day-22` | Axum 0.8: Routing (`/{id}`), Extractors & `oneshot` Testing | [Day 22](days/day-22/README.md) | ⬜ |
| 23 | W4 | `day-23` | Shared State (`State<AppState>`) & `ApiError` (`IntoResponse`) | [Day 23](days/day-23/README.md) | ⬜ |
| 24 | W4 | `day-24` | Persistensi SQLite (`rusqlite` bundled) & `spawn_blocking` | [Day 24](days/day-24/README.md) | ⬜ |
| 25 | W4 | `day-25` | Observability & Middleware (`tracing` + `tower-http`) | [Day 25](days/day-25/README.md) | ⬜ |
| 26 | W4 | `day-26` | Background Jobs & Pipeline Scraper → SQLite → REST API | [Day 26](days/day-26/README.md) | ⬜ |
| 27 | W4 | `day-27` | E2E Testing, Clippy Strict Audit & Optimasi (`Cow`, `with_capacity`) | [Day 27](days/day-27/README.md) | ⬜ |
| 28 | Cap | `rustpulse` | **Capstone 1**: Core Engine (`models`, `error`, `parser`, `scraper`, `storage`) | [Day 28](days/day-28/README.md) | ⬜ |
| 29 | Cap | `rustpulse` | **Capstone 2**: Antarmuka CLI (`clap`) & REST API (`axum`) | [Day 29](days/day-29/README.md) | ⬜ |
| 30 | Cap | `rustpulse` | **Capstone 3**: Verifikasi E2E, Dokumentasi Portfolio & Refleksi | [Day 30](days/day-30/README.md) | ⬜ |

---

## Arsitektur Capstone: `RustPulse`

```text
                ┌──────────────────────────────┐
                │   CLI (`clap`) / HTTP API    │
                │   (`axum` + `tower-http`)    │
                └──────────────┬───────────────┘
                               │
                               ▼
                ┌──────────────────────────────┐
                │  Async Scraper Engine        │
                │  (`tokio::Semaphore`+`reqwest`)
                └──────────────┬───────────────┘
                               │
                               ▼
                ┌──────────────────────────────┐
                │  HTML Parser (`scraper`)     │
                │  + CSV/JSON Exporter         │
                └──────────────┬───────────────┘
                               │
                               ▼
                ┌──────────────────────────────┐
                │  SQLite Storage (`rusqlite`) │
                │  via `spawn_blocking`        │
                └──────────────────────────────┘
```

Lihat roadmap lengkap di [ROADMAP_30_DAYS_RUST.md](ROADMAP_30_DAYS_RUST.md) dan tracker harian di [PROGRESS_TRACKER.csv](PROGRESS_TRACKER.csv).

---

## Sumber Belajar Utama (Gratis & Kurasi)

- **Bacaan Resmi**:
  - [The Rust Programming Language ("The Rust Book")](https://doc.rust-lang.org/book/)
  - [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
  - [Rustlings Interactive Exercises](https://github.com/rust-lang/rustlings)
  - [Comprehensive Rust (Google)](https://google.github.io/comprehensive-rust/)
- **Dokumentasi Ekosistem**:
  - [Docs.rs](https://docs.rs/) (`tokio`, `axum`, `serde`, `clap`, `reqwest`, `scraper`, `rusqlite`, `rayon`)
- **Channel Video YouTube Kurasi**:
  - *Let's Get Rusty* — seri pembahasan *The Rust Book* per bab
  - *No Boilerplate* — mental model Rust yang padat & visual
  - *Jeremy Chone* — praktik arsitektur Rust modern & Axum
  - *Jon Gjengset* (*Crust of Rust*) — pendalaman *lifetimes*, *iterators*, dan *concurrency*
