# 0012 - Data Resmi per Prodi UI

## Konteks

ITB mengumumkan data resmi per rumpun/fakultas, sedangkan UI mengumumkan daya tampung dan keketatan resmi per program studi. Karena itu data resmi tidak cukup disimpan hanya di level rumpun: perlu tabel data resmi per prodi. Data tetap dipisahkan dari `rujukan` (estimasi/rujukan historis per prodi).

Situs utama UI (`www.ui.ac.id`, `penerimaan.ui.ac.id`) menolak request saat pengecekan, sehingga dipakai subdomain resmi UI `simak.ui.ac.id`. Halaman ini memuat data SNBP/SNBT 2026 dan menegaskan bahwa jika ada perbedaan data SNBP/SNBT, acuan utama adalah `snpmb.id`.

## Perubahan skema

- Tabel baru:
  - `prodi_data(id, prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan)` — unique `(prodi_id, jalur, tahun, sumber)`.
  - `prodi_data_metrik(data_id, metrik, nilai)`.
- Metrik resmi per prodi yang didukung:
  - `daya_tampung`, `pendaftar`, `diterima` — bilangan bulat 0-1.000.000.
  - `persentase_keketetan` — 0-100 (persentase pendaftar yang diterima menurut halaman UI; bukan skala relatif 1-4 ITB).
- Seed model mendapat field `prodi_data`; validasi dipisah ke `src/db/seed/validate_data.rs` agar batas 300 baris tetap terpenuhi.
- Migrasi hanya menambah tabel baru (`CREATE TABLE IF NOT EXISTS`), tidak menghapus data lama.

## Seed UI

- 65 prodi S1 UI ditambahkan dengan id 221-285.
- 260 baris `prodi_data`:
  - 65 × 2 jalur (SNBP/SNBT) × `daya_tampung`.
  - 65 × 2 jalur (SNBP/SNBT) × `pendaftar`, `diterima`, `persentase_keketetan`.
- Semua baris memakai `status: "resmi"`, `tahun: 2026`, `diakses_pada: "2026-12-28"`, dan `catatan` disclaimer.
- `rujukan` per prodi tetap kosong.

Sumber resmi:

- Daya tampung: `https://simak.ui.ac.id/daya-tampung-s1-reguler-vokasi-2026`
- Keketatan: `https://simak.ui.ac.id/keketatan-s1-vokasi-ui-2025` (URL memuat 2025, tetapi judul/tabel halaman berlabel 2026)
- Cross-check acuan SNBP/SNBT: `https://snpmb.id/`

Catatan pemetaan nama: beberapa nama di tabel keketatan berbeda dari tabel daya tampung dan disatukan ke nama prodi yang sama (`Antropologi` → `Antropologi Sosial`, `Kesehatan Masyarakat` → `Ilmu Kesehatan Masyarakat`, `Psikologi` → `Ilmu Psikologi`, `Teknik Metalurgi & Material` → `Teknik Metalurgi dan Material`). Nama prodi dinormalisasi ke Title Case.

## Disclaimer data per prodi

Setiap baris `prodi_data` UI memiliki `catatan` yang menyatakan:

- data berasal dari halaman resmi SIMAK UI;
- jika terdapat perbedaan data SNBP/SNBT, acuan utama adalah `snpmb.id`;
- daya tampung/keketetan bukan ambang skor kelulusan;
- untuk baris keketatan, URL halaman memuat 2025 tetapi tabel berlabel 2026.

Angka `diterima` di halaman keketatan dapat berbeda dari `daya_tampung` (misalnya karena data SNPMB dapat berbeda); keduanya disimpan sebagai baris dengan sumber masing-masing, bukan digabung atau dikoreksi diam-diam.

## API

- `GET /ptn/{id}/prodi/{prodi_id}` mengembalikan `data_resmi` gabungan: data resmi rumpun (jika ada) dan data resmi prodi.
- `GET /ptn/1/prodi/{prodi_id}` untuk prodi UI menampilkan `rumpun: null`, `data_resmi` berisi data per prodi, dan `rujukan: []`.
- Endpoint daftar prodi belum diubah; data resmi per prodi UI saat ini diakses lewat detail prodi.

## Verifikasi

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Cek:

- `GET /ptn` → 5 PTN.
- `GET /ptn/1/prodi` → 65 prodi S1 UI.
- `GET /ptn/1/prodi/221` → Akuntansi, 4 `data_resmi` (2 jalur × 2 sumber), disclaimer ada di `catatan`, `rujukan: []`.
- `GET /ptn/2/prodi/1` → data ITB tetap seperti sebelumnya.
- `GET /ptn/1/rumpun` → `[]`.

## Catatan

- Data per prodi UI adalah data resmi kampus, bukan estimasi kelulusan.
- Perbandingan nilai rapor dan saran peningkatan belum dibuat; membutuhkan referensi nilai/ambang yang kredibel dan aturan transparan.
