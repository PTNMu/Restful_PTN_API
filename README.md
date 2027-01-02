<p align="center">
  <img src="assets/banner ptnmu.png" alt="Banner Aplikasi" width="1000" />
</p>

# PTNMu

REST API open source untuk membantu **estimasi peluang masuk Perguruan Tinggi Negeri (PTN)** berdasarkan perbandingan nilai pengguna dengan **data rujukan historis**.

> **Penting (disclaimer):** Hasil dari API ini adalah **estimasi berbasis data rujukan historis**, bukan hasil resmi seleksi dan **bukan jaminan kelulusan**. Selalu rujuk ke informasi resmi penyelenggara/pihak kampus.

## Daftar Isi

- [Tujuan](#tujuan)
- [Prinsip Data](#prinsip-data)
- [Status dan Endpoint](#status-dan-endpoint)
- [Teknologi](#teknologi)
- [Menjalankan Secara Lokal](#menjalankan-secara-lokal)
- [Konfigurasi](#konfigurasi)
- [Struktur Proyek](#struktur-proyek)
- [Referensi Dokumentasi](#referensi-dokumentasi)
- [Kontribusi](#kontribusi)
- [Keamanan dan Kualitas](#keamanan-dan-kualitas)
- [Lisensi](#lisensi)

## Tujuan

- Menyediakan API yang transparan untuk menghitung skor peluang berdasarkan data rujukan.
- Memudahkan kontribusi data rujukan PTN/prodi secara terbuka (format JSON).
- Menjaga kualitas proyek dengan workflow issue-driven, CI, dan praktik keamanan dasar.

## Prinsip Data

- **Bukan ML**: perhitungan bersifat deterministik dan dapat diaudit.
- **Jalur**: SNBP dan SNBT (Mandiri tidak termasuk).
- **Provenance wajib**: setiap angka menyertakan `status` (`resmi`/`estimasi`), `sumber`, dan `diakses_pada`.
- **Rujukan pihak ketiga**: wajib berstatus `estimasi` dengan keterangan pihak ketiga dan sumbernya; data resmi kampus tetap `resmi` dengan disclaimer bila bukan passing grade resmi.
- **Data resmi per rumpun/prodi**: daya tampung dan tingkat keketetan relatif per fakultas/sekolah/rumpun (ITB), serta data resmi per prodi (UI) yang dipisahkan dari rujukan per prodi. Data UI memakai disclaimer `catatan`: acuan SNBP/SNBT tetap `snpmb.id`.
- **Nilai rujukan**: skor acuan historis per prodi-jalur (bukan batas resmi/passing grade). Jika ada beberapa tahun, sistem memakai **tahun terbaru** per jalur.
- Respons menyertakan `tahun`, `status`, `sumber`, `diakses_pada`, dan `catatan`.

### Metrik

| Jenis Data | Metrik | Rentang / Keterangan |
| --- | --- | --- |
| Rujukan SNBP | `rata_rata_rapor` | 0–100 |
| Rujukan SNBT | `skor_total`, `pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_inggris`, `penalaran_matematika`, `literasi_bahasa_indonesia`, `literasi_ilmu_pengetahuan` | `literasi_bahasa_indonesia` s.d. 2026; `literasi_ilmu_pengetahuan` mulai 2027 |
| Resmi rumpun | `daya_tampung`, `tingkat_keketetan` | `tingkat_keketetan` memakai skala relatif 1–4 |
| Resmi prodi | `daya_tampung`, `pendaftar`, `diterima`, `persentase_keketetan` | `persentase_keketetan` adalah persentase pendaftar yang diterima (0–100), berbeda dari skala relatif 1–4 ITB |

## Status dan Endpoint

Proyek sedang dikembangkan secara bertahap. Endpoint yang tersedia saat ini:

| Method | Endpoint | Deskripsi | Query |
| --- | --- | --- | --- |
| `GET` | `/` | Pesan API + tautan dokumentasi | — |
| `GET` | `/ptn/health` | Health check | — |
| `GET` | `/ptn` | 146 PTN peserta SNPMB, urut id | Opsional: `nama` |
| `GET` | `/ptn/prodi` | Cari prodi lintas PTN; respons `{ data, pagination }`, default `per_page=20`, maks `100` | Opsional: `nama`, `jenjang`, `jalur` (`snbp`/`snbt`), `page`, `per_page` |
| `GET` | `/ptn/{id}/prodi` | Daftar prodi + rujukan terbaru per jalur; respons `{ data, pagination }`, default `per_page=20`, maks `100` | Opsional: `jalur` (`snbp`/`snbt`), `jenjang`, `page`, `per_page` |
| `GET` | `/ptn/{id}/prodi/{prodi_id}` | Detail prodi + rumpun + data resmi + seluruh rujukan historis | — |
| `GET` | `/ptn/{id}/rumpun` | Daftar rumpun/fakultas + prodi + data resmi per jalur/tahun | — |
| `POST` | `/ptn/{id}/prodi/{prodi_id}/bandingkan` | Bandingkan nilai SNBP/SNBT; saran belajar untuk SNBT | — |

### Belum Tersedia

| Fitur / Data | Status |
| --- | --- |
| Data resmi per rumpun | Baru tersedia untuk ITB (18 rumpun, tahun 2026); PTN lain belum tersedia. |
| Data resmi per prodi | Baru tersedia untuk UI (65 prodi S1, tahun 2026) dan hanya muncul di detail prodi; belum ada endpoint ringkas per prodi. |
| Rujukan SNBP | Belum tersedia; jika nanti ada data pihak ketiga, akan digunakan dengan status `estimasi`. |
| Rujukan SNBT 2026 | UNESA: 119 prodi, status `resmi`, statistik rataan peserta lolos UNESA. Skuling: 282 prodi UI/ITB/IPB/UB/ITS, status `estimasi`, keterangan pihak ketiga. Semua hanya menyimpan `skor_total`, sehingga saran fokus subtes belum dapat dibuat dari data ini. |
| Endpoint prediksi | `/ptn/predict` belum tersedia; menunggu aturan estimasi. |

## Teknologi

| Komponen | Keterangan |
| --- | --- |
| Rust | Monolith |
| Axum + Tokio | Web framework dan runtime async |
| SQLx (SQLite) | Database untuk data rujukan |
| utoipa + Swagger UI | Dokumentasi OpenAPI |
| Cache-Control | Header cache untuk endpoint GET publik (5 menit) |

## Menjalankan Secara Lokal

### Prasyarat

- Rust toolchain (stable)

### Langkah

1. Salin konfigurasi env:

   ```bash
   cp .env.example .env
   ```

2. Jalankan server:

   ```bash
   cargo run
   ```

3. Cek health dan dokumentasi:

   - Health check: `GET http://localhost:8080/ptn/health`
   - Swagger UI: `http://localhost:8080/docs`

## Konfigurasi

Lihat `.env.example`:

| Variabel | Default | Keterangan |
| --- | --- | --- |
| `HOST` | `0.0.0.0` | Alamat host server |
| `PORT` | `8080` | Port server |
| `DATABASE_URL` | `sqlite:./data/ptn.db?mode=rwc` | Koneksi database SQLite |

## Struktur Proyek

```text
src/
  main.rs        # bootstrap server
  app.rs         # router + middleware + swagger
  config.rs      # konfigurasi env
  error.rs       # format error JSON
  routes/        # routing + handler HTTP (tipis, tanpa query/logika)
  services/      # logika bisnis, validasi, orkestrasi data
  models/        # DTO/entity
  db/            # koneksi, migrasi, query SQL, load seed
  tests/         # test endpoint HTTP
data/
  seed.json      # data rujukan (kontribusi manual)
docs/            # dokumentasi perubahan (per slice/issue)
bench/
  k6-ptn.js      # skrip benchmark k6
```

## Referensi Dokumentasi

| Dokumen | Isi |
| --- | --- |
| [docs/0022-ringkasan-pencapaian-dan-roadmap.md](docs/0022-ringkasan-pencapaian-dan-roadmap.md) | Ringkasan pencapaian, kekurangan, dan roadmap |
| [docs/0013-panduan-integrasi-frontend.md](docs/0013-panduan-integrasi-frontend.md) | Panduan integrasi frontend |
| [docs/0023-pagination.md](docs/0023-pagination.md) | Pagination daftar prodi (`{ data, pagination }`, `page`/`per_page`) |
| [docs/0015-panduan-deploy-hosting.md](docs/0015-panduan-deploy-hosting.md) | Panduan deploy hosting (Railway, dengan catatan alternatif Render/Docker) |
| [docs/0018-data-ptn-nasional-dan-rujukan-estimasi.md](docs/0018-data-ptn-nasional-dan-rujukan-estimasi.md) | Catatan data PTN nasional dan rujukan estimasi |

## Kontribusi

Kontribusi sangat terbuka (kode maupun data rujukan). Baca [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkas:

- Gunakan workflow **issue-driven**: buat/ambil issue dulu sebelum perubahan.
- Setiap perubahan menyertakan dokumen di folder `docs/`.
- Pastikan lolos `cargo fmt`, `cargo clippy`, dan `cargo test`.

## Keamanan dan Kualitas

- Validasi input dan respons error konsisten.
- Tanpa rate limiting berbasis IP agar pengguna di jaringan/NAT yang sama tidak saling memblokir.
- Constraint data untuk mencegah duplikasi data rujukan.
- CI menjalankan pengecekan format, lint (SAST dasar via clippy), test, dan audit dependency.

Laporkan isu keamanan melalui issue dengan label `security` (tanpa mengekspos detail eksploit sensitif secara publik bila berisiko).

## Lisensi

[MIT](LICENSE)
