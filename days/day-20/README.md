# Day 20: HTTP Client (reqwest) & HTML Parsing dengan CSS Selector (scraper)

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-20`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **HTTP Client (reqwest) & HTML Parsing dengan CSS Selector (scraper)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-20`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `requests` + `BeautifulSoup` | `reqwest::Client` (async dengan connection pooling + `rustls` bawaan) + `scraper` (`Html::parse_document` & `Selector::parse`) berjalan beberapa kali lipat lebih cepat dan aman memori. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `reqwest` (`ClientBuilder`) dan `scraper` (`Html`, `Selector`). Cek fixture lokal `days/day-20/fixtures/sample_page.html` untuk test offline.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-20/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi `build_http_client(timeout_secs: u64) -> anyhow::Result<reqwest::Client>` dengan custom `user_agent` dan `timeout`.
2. Lengkapi `fetch_html(client: &reqwest::Client, url: &str) -> anyhow::Result<String>` (`error_for_status()?.text().await`).
3. Lengkapi `extract_articles_from_html(html: &str) -> anyhow::Result<Vec<ScrapedArticle>>` mengekstrak `article.post` (`.title`, `a.link[href]`, `.summary`).
4. Lengkapi `extract_links_from_html(html: &str) -> anyhow::Result<Vec<String>>` mengambil semua `href` pada tag `a[href]`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan validasi URL dan parsing tanggal/tag di `extract_articles_from_html`, lalu uji `fetch_html` secara opsional lewat `main.rs`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 20 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 20 menghubungkan pengalaman scraping Python (`scraping-kata-kerja`) dengan `reqwest` + `scraper` di Rust! Jelaskan mengapa kita harus membuat satu `reqwest::Client` untuk dipakai ulang (*connection pooling*) dan cara aman menangani `Selector::parse` yang mengembalikan `Result`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-20

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-20 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-20 --all-targets -- -D warnings
cargo test -p day-20
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 20
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-20/src/lib.rs`
- [ ] Seluruh test Day 20 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-20 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
