# Roadmap Belajar Bahasa Pemrograman Rust — 30 Hari (`ahmadadam08`)

> **Target Waktu**: 30 Hari × 2–3 jam/hari (Total ~75 jam praktik & teori)  
> **Profil Pembelajar**: Berpengalaman di Java & Python, belajar Rust dari nol hingga siap membangun CLI cepat, data pipeline konkuren, dan backend REST API modern.  
> **Capstone Project**: `RustPulse` — Concurrent Web Scraper & Data Pipeline (CLI + REST API Axum + SQLite + Export CSV/JSON).

---

## 1. Strategi & Alokasi Waktu Harian (2–3 Jam)

| Blok Waktu | Durasi | Fokus Aktivitas | Target Output |
| --- | --- | --- | --- |
| **Blok 1: Pahami Konsep** | 35–45 menit | Baca bab *The Rust Book* / docs resmi, tonton 1 video singkat, dan pelajari catatan jembatan Java/Python → Rust di `README.md` harian. | Mental model jelas sebelum menyentuh compiler. |
| **Blok 2: Coding & TDD** | 75–100 menit | Isi fungsi starter (`todo!()`) di `src/lib.rs` & `src/main.rs`, jalankan `cargo test -p day-XX -- --ignored`, lalu hapus `#[ignore]`. | Seluruh unit test & binary harian lulus. |
| **Blok 3: Polish & Refleksi** | 20–35 menit | Kerjakan *Bonus Challenge*, jalankan `cargo clippy` dan `cargo fmt`, pakai **Prompt Konversasi Harian** untuk review, update `PROGRESS_TRACKER.csv`, dan commit ke GitHub. | Code bersih tanpa warning & progres tercatat. |

---

## 2. Jembatan Mental Model: Java & Python → Rust

| Konsep | Di Java | Di Python | Di Rust |
| --- | --- | --- | --- |
| Manajemen Memori | Garbage Collector (JVM) | Reference Counting + GC | **Ownership & Borrowing** dicek saat compile (tanpa GC!) |
| Nilai Kosong | `null` (rawan NPE) | `None` (dicek saat runtime) | **`Option<T>`** (`Some(v)` / `None`), wajib ditangani compiler |
| Penanganan Error | `try / catch` + Exception | `try / except` | **`Result<T, E>`** + operator `?` (eksplisit sebagai nilai return) |
| Polimorfisme | `class` + `interface` + inheritance | Duck typing / ABC | **`struct` + `enum` + `trait`** (komposisi murni, tanpa inheritance) |
| Data Class / Model | POJO / `record` | `@dataclass` / `pydantic` | **`struct` + `#[derive(Debug, Clone, Serialize)]`** |
| Koleksi & Transformasi | `List`/`Map` + Java Streams | `list`/`dict` + Comprehension | **`Vec`/`HashMap` + Zero-cost `Iterator`** (`.iter().filter().map()`) |
| Concurrency | OS Threads / Virtual Threads | `threading` (terbatas GIL) / `asyncio` | **Fearless Threads** (tanpa GIL!) & **Tokio Async** |
| Ekosistem Web/CLI/Data | Maven/Gradle + Spring Boot | `pip` + `argparse` + FastAPI + Pandas | **Cargo** + `clap` + `axum` + `rayon` + `reqwest`/`scraper` |

---

## 3. Rincian Kurikulum Mingguan (Hari 01 – Hari 30)

### Minggu 1 (Day 01–07): Fondasi Bahasa, Ownership & Tipe Data (`std` murni)
- **Target Kompetensi**: Memahami sintaks Rust tanpa rasa frustrasi menghadapi *borrow checker*, menguasai `Ownership`/`Borrowing`/`Slices`, memodelkan domain dengan `struct` dan `enum`, serta menghasilkan CLI pertama berbasis `std`.
- **Day 01 (`day-01`)**: Toolchain (`rustup`, `cargo`, `clippy`, `rustfmt`), `let` vs `mut`, shadowing, tipe skalar/compound, fungsi & ekspresi.
- **Day 02 (`day-02`)**: Control flow (`if` sebagai expression, `loop` ber-return value, `while`, `for`) dan pattern matching dasar dengan `match`.
- **Day 03 (`day-03`)**: **Ownership & Move Semantics** — stack vs heap, aturan kepemilikan tunggal, `Move`, `Copy` trait, dan `Clone`.
- **Day 04 (`day-04`)**: **Borrowing & Slices** — referensi immutable (`&T`), referensi mutable eksklusif (`&mut T`), dan string/array slices (`&str`, `&[T]`).
- **Day 05 (`day-05`)**: **Structs & Methods** — mendefinisikan struct, associated functions (`Self::new`), methods (`&self` vs `&mut self`), dan `#[derive(...)]`.
- **Day 06 (`day-06`)**: **Enums & Pattern Matching Lanjutan** — enum dengan payload data, `Option<T>`, `if let`, `let ... else`, dan match guards.
- **Day 07 (`day-07`) — Mini-Project W1**: **CLI Text & Log Analyzer** — membaca argumen CLI (`std::env::args`) dan file log (`std::fs`), parsing baris log, memfilter level (`INFO`/`WARN`/`ERROR`), dan menghitung frekuensi kata.

### Minggu 2 (Day 08–14): Collections, Error Handling, Traits, Generics & Iterators
- **Target Kompetensi**: Menulis kode Rust yang modular, aman dari panic, reusable melalui `trait` dan `generics`, memahami cara kerja *lifetimes*, serta terbiasa menulis transformasi data deklaratif dengan `Iterator`.
- **Day 08 (`day-08`)**: **Collections** — `Vec<T>`, UTF-8 `String` vs `&str`, `HashMap` dengan Entry API (`.entry().or_insert()`), dan `HashSet`.
- **Day 09 (`day-09`)**: **Error Handling Dasar** — `Result<T, E>`, operator propagasi `?`, combinator (`map_err`, `ok_or`), dan custom error enum dengan `Display` + `std::error::Error`.
- **Day 10 (`day-10`)**: **Error Handling Produksi** — mendesain error library dengan `thiserror` dan error aplikasi/CLI dengan `anyhow` + konteks error.
- **Day 11 (`day-11`)**: **Generics & Traits** — mendefinisikan `trait`, generic bounds (`<T: Trait>` / `where`), `impl Trait`, trait objects (`Box<dyn Trait>`), serta `From`/`Into`.
- **Day 12 (`day-12`)**: **Lifetimes** — anotasi lifetime `'a` pada fungsi & struct, lifetime elision rules, `'static`, dan kapan memilih `&'a str` vs `String`.
- **Day 13 (`day-13`)**: **Closures & Iterators** — `Fn`, `FnMut`, `FnOnce`, adaptor iterator (`map`, `filter`, `fold`, `collect::<Result<Vec<_>, _>>()`), serta menulis custom `Iterator`.
- **Day 14 (`day-14`) — Mini-Project W2**: **Modular Library (`mini_store`)** — memisahkan modul (`models`, `store`, `exporter`), memahami smart pointers (`Box`, `Rc`, `RefCell`), dan menulis unit test, doc test, serta integration test (`tests/`).

### Minggu 3 (Day 15–21): Rust sebagai Alternatif Cepat Python (CLI, Data Paralel & Async Scraping)
- **Target Kompetensi**: Membangun tool CLI modern, melakukan parsing & serialisasi JSON/CSV berkecepatan tinggi secara paralel, menjalankan worker pool multithreaded, serta melakukan web scraping asinkron terkontrol.
- **Day 15 (`day-15`)**: **CLI Profesional (`clap`)** — derive macro `#[derive(Parser)]`, subcommands (`fetch`, `parse`, `export`), flag opsional, dan custom value parser.
- **Day 16 (`day-16`)**: **JSON & Data Modeling (`serde` + `serde_json`)** — `#[serde(rename, default)]`, tagged enums (`#[serde(tag = "type")]`), dan navigasi JSON dinamis (`serde_json::Value`).
- **Day 17 (`day-17`)**: **Fast CSV & Data Parallelism (`csv` + `rayon`)** — membaca/menulis CSV terstruktur dan agregasi dataset besar secara paralel menggunakan `par_iter()`.
- **Day 18 (`day-18`)**: **Multithreading (`std::thread`, `mpsc`, `Arc<Mutex<T>>`)** — eksekusi multi-core bebas GIL, komunikasi antar-thread via channel, dan shared counter aman.
- **Day 19 (`day-19`)**: **Async/Await & Tokio** — `#[tokio::main]`, `tokio::spawn`, `tokio::join!`, `tokio::select!`, `tokio::time::timeout`, dan pembatasan concurrency dengan `Semaphore`.
- **Day 20 (`day-20`)**: **HTTP Client (`reqwest`) & HTML Parsing (`scraper`)** — membangun `reqwest::Client` reusable, mengambil halaman web, dan mengekstrak elemen DOM via CSS selector.
- **Day 21 (`day-21`) — Mini-Project W3**: **Concurrent Async Web Scraper CLI** — menggabungkan `clap` + `tokio` + `Semaphore` + `reqwest` + `scraper` + export ke JSON & CSV.

### Minggu 4 (Day 22–27): Backend REST API (`axum`), SQLite & Production Readiness
- **Target Kompetensi**: Merancang REST API modular menggunakan Axum 0.8, mengelola database SQLite secara aman dalam konteks async, menambahkan logging terstruktur & middleware, serta menguji seluruh API secara *end-to-end*.
- **Day 22 (`day-22`)**: **Pengantar Axum 0.8** — routing (`/{id}`), extractors (`Path`, `Query`, `Json`), response `StatusCode`, dan pengujian router tanpa port menggunakan `tower::ServiceExt::oneshot`.
- **Day 23 (`day-23`)**: **Shared State & Error Response** — `State<AppState>` dengan `Arc<RwLock<...>>`, CRUD API in-memory lengkap, dan implementasi `IntoResponse` untuk `ApiError` JSON.
- **Day 24 (`day-24`)**: **Persistensi SQLite (`rusqlite`)** — desain repository pattern dengan `rusqlite` fitur `bundled`, parameterized queries, `Connection::open_in_memory()`, dan integrasi async via `tokio::task::spawn_blocking`.
- **Day 25 (`day-25`)**: **Observability & Middleware** — structured logging dengan `tracing` & `tracing-subscriber` (`env-filter`), `TraceLayer`, `CorsLayer` (`tower-http`), serta `ServerConfig`.
- **Day 26 (`day-26`)**: **Background Jobs & Pipeline** — antrean job asinkron (`tokio::spawn` / `mpsc`) untuk menghubungkan proses scraping/parsing → SQLite → REST API (`POST /jobs`, `GET /jobs/{id}`).
- **Day 27 (`day-27`)**: **E2E Testing, Clippy Audit & Optimasi** — integration testing penuh (`tests/api_integration.rs`), eliminasi alokasi berlebih (`Cow<'a, str>`, `Vec::with_capacity`), dan audit `clippy -D warnings`.

### Capstone Project (Day 28–30): `RustPulse`
Proyek akhir terpadu di [`capstone/rustpulse`](capstone/rustpulse) yang menyatukan seluruh materi Minggu 1–4:
- **Day 28 (`days/day-28/README.md`)**: **Core Engine `RustPulse`** — implementasi `models`, `error`, `parser` (`scraper`), `scraper_engine` (bounded concurrency via `Semaphore` + retry), dan `storage` (`SqliteRepository`).
- **Day 29 (`days/day-29/README.md`)**: **Antarmuka CLI & REST API `RustPulse`** — lengkapi subcommand `clap` (`scrape`, `list`, `export`, `serve`) dan endpoint Axum (`GET /health`, `POST /api/scrape`, `GET /api/records`, `GET /api/records/{id}`, `GET /api/export/csv`) lengkap dengan `tracing` & CORS.
- **Day 30 (`days/day-30/README.md`)**: **Verifikasi E2E & Polish Portofolio** — luluskan test milestone `day30_e2e`, audit `cargo clippy --workspace --all-targets -- -D warnings`, tulis dokumentasi API + contoh `curl`, dan lakukan refleksi 30 hari.

---

## 4. Referensi Video & Bacaan per Minggu

- **Minggu 1**: *The Rust Book* Bab 1–6 • *Let's Get Rusty* ("The Rust Lang Book" episodes 1–6) • *No Boilerplate* ("Rust is hard, actually" / "Memory safety").
- **Minggu 2**: *The Rust Book* Bab 8–13, 15 • *Jon Gjengset — Crust of Rust* ("Lifetime Annotations", "Iterators").
- **Minggu 3**: Docs `clap`, `serde`, `rayon`, `tokio`, `reqwest`, `scraper` • *Let's Get Rusty* (Tokio Async & Error Handling) • *Rust by Example*.
- **Minggu 4 & Capstone**: *Jeremy Chone* ("Rust Axum Full Course") • Docs `axum 0.8`, `tower-http`, `rusqlite`, `tracing`.

---

## 5. Cara Menggunakan Folder Ini Bersama AI Mentor

Di setiap file panduan harian (`days/day-XX/README.md` dan folder Google Drive mingguan), tersedia bagian **"Prompt Sesi Belajar / Konversasi Harian"**. Anda cukup menyalin prompt tersebut saat membuka chat baru setiap hari agar AI langsung memandu sesi 2–3 jam Anda: menjelaskan konsep dalam konteks Java/Python, memberi mini-quiz sebelum coding, dan mereview hasil kode Anda.
