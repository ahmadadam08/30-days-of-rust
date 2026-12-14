# Day 15: CLI Profesional dengan clap (Derive, Subcommands, Flags & Validasi)

- **Minggu**: Minggu 3 — CLI, Data Cepat & Async Scraping
- **Paket Cargo**: `day-15`
- **Estimasi Waktu**: 2.5 jam (intensif)

---

## Tujuan Belajar

- Memahami konsep inti **CLI Profesional dengan clap (Derive, Subcommands, Flags & Validasi)** secara mendalam.
- Menjembatani kebiasaan pemrograman Java/Python ke pola Rust yang aman dan idiomatik.
- Menyelesaikan seluruh unit test latihan dan audit Clippy pada paket `day-15`.

---

## Jembatan Mental Model: Java & Python → Rust

| Di Java / Python | Mental Model Rust |
| --- | --- |
| Python `argparse` / `click` / `typer` | `clap` v4 dengan `#[derive(Parser)]` otomatis menghasilkan `--help`, `--version`, validasi tipe, dan pesan error CLI berwarna saat compile time. |
| Subcommands seperti `git` atau `cargo` | Cukup definisikan `enum Commands { Fetch(...), Parse(...), Export(...) }` dengan `#[derive(Subcommand)]`. |

---

## Alokasi Waktu (2.5 jam)

### Sesi 1 — Materi Bacaan & Video (35–45 menit)
- **Bacaan & Video Kurasi**: Dokumentasi `clap` v4 (Derive Tutorial) & *Command Line Applications in Rust*. Video: *Let's Get Rusty — Building CLI Apps in Rust with Clap*.
- Catat poin penting di buku catatan atau komentar singkat sebelum mulai menyentuh kode.

### Sesi 2 — Panduan Praktik Coding (75–100 menit)
Buka `days/day-15/src/lib.rs` dan kerjakan tugas berikut secara berurutan:

1. Lengkapi atribut `#[command(...)]` dan `#[arg(...)]` pada `Cli` dan `Commands` (`Fetch`, `Parse`, `Export`).
2. Lengkapi `validate_concurrency(raw: &str) -> Result<usize, String>` sebagai custom `value_parser` (hanya terima `1..=64`).
3. Lengkapi `parse_cli_from(args: &[&str]) -> anyhow::Result<Cli>` dan `describe_cli_action(cli: &Cli) -> String`.

### Sesi 3 — Bonus Challenge, Review & Commit (20–35 menit)
- **Bonus Challenge**: Tambahkan global flag `--verbose` (`-v`) dan uji output `--help` dengan menjalankan `cargo run -p day-15 -- --help`.
- Hapus atribut `#[ignore = "..."]` pada test yang sudah lulus agar ikut berjalan di CI GitHub Actions.
- Perbarui status Day 15 di `PROGRESS_TRACKER.csv`, lalu `git add`, `git commit`, dan `git push`.

---

## Prompt Sesi Belajar / Konversasi Harian

Salin prompt di bawah ini saat memulai sesi konversasi belajar Anda hari ini bersama AI mentor:

```text
Hari 15 membahas pembuatan CLI profesional menggunakan `clap` v4 Derive API. Bandingkan `clap` dengan `argparse`/`typer` di Python, jelaskan cara kerja `#[arg(value_parser = ...)]`, dan bantu saya merancang subcommand `fetch`, `parse`, dan `export` di `days/day-15/src/lib.rs`.
```

---

## Perintah Verifikasi

```bash
# Jalankan runner / CLI harian
cargo run -p day-15

# Jalankan seluruh latihan test hari ini (yang masih bertanda #[ignore])
cargo test -p day-15 -- --ignored

# Setelah menghapus #[ignore], cek keseluruhan quality gate
cargo fmt --all -- --check
cargo clippy -p day-15 --all-targets -- -D warnings
cargo test -p day-15
```

---

## Checklist Harian

- [ ] Menyelesaikan bacaan & video materi Day 15
- [ ] Mengimplementasikan semua fungsi/modul target pada `days/day-15/src/lib.rs`
- [ ] Seluruh test Day 15 lulus & `#[ignore]` sudah dihapus
- [ ] `cargo fmt --check` dan `cargo clippy -p day-15 --all-targets -- -D warnings` bersih (0 warnings)
- [ ] Update `PROGRESS_TRACKER.csv` dan push commit ke GitHub
