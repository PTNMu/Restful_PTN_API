<p align="center">
  <img src="assets/banner ptnmu.png" alt="Banner Aplikasi" width="1000" />
</p>

# PTNMu

REST API open source untuk membantu **estimasi peluang masuk Perguruan Tinggi Negeri (PTN)** berdasarkan perbandingan nilai pengguna dengan **data rujukan historis**.

> **Penting (disclaimer):** Hasil dari API ini adalah **estimasi berbasis data rujukan historis**, bukan hasil resmi seleksi dan **bukan jaminan kelulusan**. Selalu rujuk ke informasi resmi penyelenggara/pihak kampus.

## Tujuan

- Menyediakan API yang transparan untuk menghitung skor peluang berdasarkan data rujukan.
- Memudahkan kontribusi data rujukan PTN/prodi secara terbuka (format JSON).
- Menjaga kualitas proyek dengan workflow issue-driven, CI, dan praktik keamanan dasar.

## Prinsip data

- **Bukan ML**: perhitungan bersifat deterministik dan dapat diaudit.
- **Jalur**: SNBP dan SNBT (Mandiri tidak termasuk).
- **Provenance wajib**: setiap angka menyertakan `status` (`resmi`/`estimasi`), `sumber`, dan `diakses_pada`.
- **Rujukan pihak ketiga**: wajib berstatus `estimasi` dengan keterangan pihak ketiga dan sumbernya; data resmi kampus tetap `resmi` dengan disclaimer bila bukan passing grade resmi.
- **Data resmi per rumpun/prodi**: daya tampung dan tingkat keketetan relatif per fakultas/sekolah/rumpun (ITB), serta data resmi per prodi (UI) yang dipisahkan dari rujukan per prodi. Data UI memakai disclaimer `catatan`: acuan SNBP/SNBT tetap `snpmb.id`.
- **Metrik rujukan per jalur**:
  - SNBP: `rata_rata_rapor` (0-100)
  - SNBT: `skor_total` dan subtes (`pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_inggris`, `penalaran_matematika`, serta `literasi_bahasa_indonesia` s.d. 2026 atau `literasi_ilmu_pengetahuan` mulai 2027)
- **Metrik resmi rumpun**: `daya_tampung` dan `tingkat_keketetan` (1-4).
- **Metrik resmi prodi**: `daya_tampung`, `pendaftar`, `diterima`, dan `persentase_keketetan` (persentase pendaftar yang diterima, 0-100; berbeda dari skala relatif 1-4 ITB).
- **Nilai rujukan**: skor acuan historis per prodi-jalur (bukan batas resmi/passing grade). Jika ada beberapa tahun, sistem memakai **tahun terbaru** per jalur.
- Respons menyertakan `tahun`, `status`, `sumber`, `diakses_pada`, dan `catatan`.

## Status

Project sedang dikembangkan bertahap.

Tersedia saat ini:
- `GET /` (pesan API + tautan dokumentasi)
- `GET /ptn/health`
- `GET /ptn` (146 PTN peserta SNPMB, urut id, opsional `?nama=` untuk cari nama PTN)
- `GET /ptn/prodi` (cari prodi lintas PTN, opsional `?nama=`, `?jenjang=`, `?jalur=snbp|snbt`, `?page=`, `?per_page=`; respons `{ data, pagination }`, default `per_page=20`, maks `100`)
- `GET /ptn/{id}/prodi` (daftar prodi + rujukan terbaru per jalur, opsional `?jalur=snbp|snbt`, `?jenjang=`, `?page=`, `?per_page=`; respons `{ data, pagination }`, default `per_page=20`, maks `100`)
- `GET /ptn/{id}/prodi/{prodi_id}` (detail prodi + rumpun + data resmi + seluruh rujukan historis)
- `GET /ptn/{id}/rumpun` (daftar rumpun/fakultas + prodi + data resmi per jalur/tahun)
- `POST /ptn/{id}/prodi/{prodi_id}/bandingkan` (bandingkan nilai SNBP/SNBT; saran belajar untuk SNBT)

Belum tersedia:
- Data resmi per rumpun untuk PTN selain ITB (ITB sudah tersedia untuk 18 rumpun, tahun 2026).
- Data resmi per prodi baru tersedia untuk UI (65 prodi S1, tahun 2026) dan hanya muncul di detail prodi; belum ada endpoint ringkas per prodi.
- Rujukan SNBP belum tersedia; jika nanti ada data pihak ketiga, akan digunakan dengan status `estimasi`. Rujukan SNBT 2026 tersedia untuk UNESA (119 prodi, `resmi`, statistik rataan peserta lolos UNESA) dan estimasi Skuling untuk UI/ITB/IPB/UB/ITS (282 prodi, `estimasi`, keterangan pihak ketiga); semuanya hanya menyimpan `skor_total` sehingga saran fokus subtes belum dapat dibuat dari data ini.
- Endpoint prediksi (`/ptn/predict`) — menunggu aturan estimasi.

## Teknologi

- Rust (monolith)
- Axum + Tokio
- SQLx (SQLite) untuk data rujukan
- utoipa + Swagger UI (dokumentasi OpenAPI)
- Cache-Control untuk endpoint GET publik (5 menit)

## Menjalankan secara lokal

### Prasyarat

- Rust toolchain (stable)

### Langkah

1. Salin env contoh:

   ```bash
   cp .env.example .env
   ```

2. Jalankan server:

   ```bash
   cargo run
   ```

3. Cek health:

   - `GET http://localhost:8080/ptn/health`
   - Swagger UI: `http://localhost:8080/docs`

## Konfigurasi (.env)

Lihat `.env.example`:

- `HOST` (default `0.0.0.0`)
- `PORT` (default `8080`)
- `DATABASE_URL` (default `sqlite:./data/ptn.db?mode=rwc`)

## Struktur proyek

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

Ringkasan pencapaian, kekurangan, dan roadmap: [docs/0022-ringkasan-pencapaian-dan-roadmap.md](docs/0022-ringkasan-pencapaian-dan-roadmap.md).
Panduan integrasi frontend: [docs/0013-panduan-integrasi-frontend.md](docs/0013-panduan-integrasi-frontend.md).

Pagination daftar prodi (`{ data, pagination }`, `page`/`per_page`): [docs/0023-pagination.md](docs/0023-pagination.md).
Panduan deploy hosting (Render/Docker): [docs/0015-panduan-deploy-hosting.md](docs/0015-panduan-deploy-hosting.md).

Panduan deploy hosting (Railway, dengan catatan alternatif Render/Docker): [docs/0015-panduan-deploy-hosting.md](docs/0015-panduan-deploy-hosting.md).

Catatan data PTN nasional dan rujukan estimasi: [docs/0018-data-ptn-nasional-dan-rujukan-estimasi.md](docs/0018-data-ptn-nasional-dan-rujukan-estimasi.md).

## Kontribusi

Kontribusi sangat terbuka (kode maupun data rujukan). Baca [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkas:
- Gunakan workflow **issue-driven**: buat/ambil issue dulu sebelum perubahan.
- Setiap perubahan menyertakan dokumen di folder `docs/`.
- Pastikan lolos `cargo fmt`, `cargo clippy`, dan `cargo test`.

## Keamanan & kualitas

- Validasi input dan respons error konsisten.
- Tanpa rate limiting berbasis IP agar pengguna di jaringan/NAT yang sama tidak saling memblokir.
- Constraint data untuk mencegah duplikasi data rujukan.
- CI menjalankan pengecekan format, lint (SAST dasar via clippy), test, dan audit dependency.

Laporkan isu keamanan melalui issue dengan label `security` (tanpa mengekspos detail eksploit sensitif secara publik bila berisiko).

## Lisensi

[MIT](LICENSE)
