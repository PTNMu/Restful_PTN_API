# 0011 - Data Resmi per Rumpun dan Provenance Wajib

## Konteks

Aplikasi perlu dibedakan sebagai sumber data yang bisa diaudit, bukan kumpulan angka passing grade. ITB menyeleksi SNBP/SNBT di tingkat **fakultas/sekolah/rumpun**, lalu menjuruskan ke prodi setelah tahun pertama. Karena itu data resmi disimpan di tingkat rumpun, bukan dipaksakan per prodi.

50 rujukan Skuling sebelumnya adalah estimasi pihak ketiga per prodi dan tidak bisa diverifikasi ke SNPMB/ITB. Data tersebut dihapus dari `rujukan`.

## Perubahan skema

- Tabel baru:
  - `rumpun(id, ptn_id, kode, nama)` — unique `(ptn_id, kode)`.
  - `prodi_rumpun(prodi_id, rumpun_id)` — mapping prodi ke rumpun.
  - `rumpun_data(id, rumpun_id, jalur, tahun, status, sumber, diakses_pada, catatan)` — unique `(rumpun_id, jalur, tahun, sumber)`.
  - `rumpun_data_metrik(data_id, metrik, nilai)` — metrik `daya_tampung` dan `tingkat_keketetan`.
- Tabel `rujukan` ditambah kolom wajib `status` (`resmi`/`estimasi`) dan `diakses_pada` (`YYYY-MM-DD`).
- Migrasi membuang tabel `rujukan` lama yang belum punya kolom `status`; rujukan dimuat ulang dari seed. Jika database lama berisi rujukan manual, data itu ikut terhapus.

## Seed ITB

- 18 rumpun ITB (tanpa rumpun kampus Cirebon karena prodi Cirebon belum ada di direktori).
- 50 mapping prodi ITB ke rumpun.
- 54 baris data resmi:
  - 18 × daya tampung SNBP 2026
  - 18 × daya tampung SNBT 2026
  - 18 × tingkat keketetan relatif SNBT 2026
- `rujukan` per prodi dikosongkan.

Sumber resmi:
- Daya tampung 2026/2027: `https://admission.itb.ac.id/id/program/sarjana/daya-tampung-dan-keketatan-relatif` (halaman resmi ITB Admission; tabel ini tidak lagi ditampilkan di situs baru saat pengecekan, data diambil dari halaman resmi yang terindeks).
- Tingkat keketetan relatif SNBT 2026: `https://admission.itb.ac.id/sarjana/snbt` (halaman aktif, diakses 2026-12-28).
- Mapping prodi ke rumpun: tabel pilihan SNBP/SNBT ITB Admission.

## API

- Endpoint baru `GET /ptn/{id}/rumpun` mengembalikan daftar rumpun, prodi di dalamnya, dan `data_resmi`.
- `GET /ptn/{id}/prodi/{prodi_id}` sekarang mengembalikan `rumpun`, `data_resmi`, dan `rujukan` secara terpisah.
- Setiap data membawa `status`, `sumber`, `diakses_pada`, dan `catatan`.
- `GET /ptn/{id}/rumpun` untuk PTN tanpa data rumpun mengembalikan `[]`; PTN tidak ada mengembalikan 404.

## Verifikasi

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Cek:
- `GET /ptn/2/rumpun` → 18 rumpun, total 54 data resmi.
- `GET /ptn/2/prodi/1` → Meteorologi, rumpun FITB, 3 data resmi, `rujukan: []`.
- `GET /ptn/2/prodi?jalur=snbt` → 50 prodi, semua `rujukan: []`.
- `GET /ptn/1/rumpun` → `[]`.

## Catatan

- Daya tampung dan tingkat keketetan adalah data resmi per rumpun, bukan ambang skor per prodi.
- Masih belum ada sumber resmi untuk skor minimum/rata-rata rapor per prodi.
- Tautan halaman daya tampung perlu dicek ulang saat situs ITB migrasi; `diakses_pada` dan `catatan` disimpan per data untuk audit.
