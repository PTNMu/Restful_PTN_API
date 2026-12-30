# 0018 - Data PTN Nasional, Urutan ID, dan Rujukan Estimasi

## Konteks

Pengguna meminta:
1. Daftar PTN mencakup seluruh Indonesia, bukan hanya lima PTN besar.
2. Data rujukan dari UNESA dan Skuling boleh dipakai asal jelas sebagai estimasi/bukan angka resmi kelulusan.
3. `GET /ptn` diurutkan berdasarkan `id` mulai dari 1.

Sebelumnya `GET /ptn` memakai `ORDER BY nama ASC`, sehingga urutannya tidak dimulai dari id 1.

## Perubahan

### Urutan daftar PTN

- `src/db/ptn.rs`: query `list_ptn` diubah dari `ORDER BY nama ASC` menjadi `ORDER BY id ASC`.
- `src/tests/ptn.rs`: test `daftar_ptn_urut_id_asc` memastikan urutan tetap berdasarkan id meskipun nama tidak urut.

### Direktori PTN dan prodi nasional

- `ptn`: dari 5 menjadi **146 PTN peserta SNPMB 2026** (76 PTN akademik, 44 PTN vokasi, 26 PTKIN).
  - Sumber daftar PTN: data resmi SNPMB yang diarsipkan di `https://web.archive.org/web/20261102032505id_/https://snpmb.id/proxy-ptn-sn.php` (diakses 2026-12-30).
  - Id 1-5 dipertahankan (UI, ITB, IPB University, UB, ITS). Id 6-146 diberikan urut alfabetis berdasarkan nama yang dinormalisasi ke Title Case.
- `prodi`: dari 285 menjadi **5.106 prodi** (S1, D4, D3).
  - 285 prodi lama (id 1-285) tidak diubah agar relasi rujukan/rumpun/data resmi tetap valid.
  - 4.821 prodi baru untuk 140 PTN berasal dari CSV `https://raw.githubusercontent.com/ghalyrizqi/snpmb-insight/main/public/snpmb_prodi.csv` (diakses 2026-12-30; turunan data SNPMB 2026).
  - PTN lama tidak ditambah dari CSV agar tidak menduplikasi/mencampur prodi yang sudah dikurasi (khususnya ITB yang di CSV tercatat per rumpun).
  - Universitas Terbuka ada di daftar PTN tetapi tidak memiliki baris prodi di CSV tersebut.
  - Angka `daya_tampung_2026`/`peminat_2025` dari CSV **belum** dimasukkan ke `prodi_data` karena CSV adalah mirror pihak ketiga; data resmi per prodi tetap hanya dari sumber resmi yang sudah tervalidasi.

### Rujukan SNBT 2026

Total **401 rujukan** ditambahkan, semuanya `jalur: "snbt"`, `tahun: 2026`, metrik `skor_total`, tanpa mengarang metrik subtes:

- **UNESA, 119 prodi, `status: "resmi"`**
  - Sumber: `https://admisi.unesa.ac.id/page/daftar-nilai-utbk-lolos-unesa-tahun-2026` (diakses 2026-12-30).
  - Nilai `skor_total` adalah rataan UTBK peserta lolos SNBT 2026 dari tabel resmi UNESA (skor min/maks tidak disimpan karena skema rujukan hanya menyimpan satu nilai per metrik).
  - `catatan` menegaskan data ini bukan passing grade resmi SNPMB; perbandingan hanya estimasi posisi terhadap rataan historis.
  - `status: "resmi"` dipakai karena sumbernya resmi kampus, bukan pihak ketiga.
- **Skuling, 282 prodi pada 5 PTN lama, `status: "estimasi"`**
  - Sumber per PTN: `https://skuling.id/jurusan/kampus/{ui,itb,ipb,ub,its}/` (diakses 2026-12-30).
  - Cakupan: UI 64, ITB 50, IPB 45, UB 76, ITS 47 prodi.
  - Hanya baris S1/reguler yang dipetakan; baris D3/D4 dan kampus cabang diabaikan. Nama yang ambigu/tidak ada di direktori dilewati (UI `Bisnis Islam`, IPB `Sosiologi`, UB `Teknologi Bioproses`).
  - `catatan` menyatakan angka adalah estimasi skor minimum dari laporan peserta lulus, bukan passing grade resmi SNPMB.

## Dampak

- `GET /ptn` mengembalikan 146 PTN urut id 1-146; id 1 tetap Universitas Indonesia.
- `GET /ptn/prodi` dan `GET /ptn/{id}/prodi` mencakup 5.106 prodi di seluruh PTN peserta SNPMB.
- `POST /ptn/115/prodi/{id}/bandingkan` untuk UNESA dan prodi terkait di UI/ITB/IPB/UB/ITS dapat mengembalikan `status_referensi: "tersedia"` untuk SNBT.
- Respons `bandingkan` tetap menyertakan `referensi.status`, `sumber`, `diakses_pada`, dan `catatan`.
- Karena rujukan hanya menyimpan `skor_total`, `fokus` belajar SNBT tetap kosong sampai tersedia data rujukan per subtes; sistem tidak mengarang nilai subtes.
- Jalur SNBP masih belum memiliki rujukan; tidak ada perubahan skema database.

## Verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Hasil: 43 test lulus.

Cek lokal:
- `GET /ptn` → 146 entri, id pertama 1, urut naik.
- `GET /ptn/115/prodi` → 119 prodi UNESA, semuanya memiliki rujukan SNBT 2026.
- `GET /ptn/1/prodi/221` → Akuntansi UI memiliki rujukan `estimasi` Skuling; `data_resmi` UI tetap utuh.
- `POST /ptn/115/prodi/{id}/bandingkan` dengan `skor_total` mengembalikan referensi UNESA berstatus `resmi` dan `catatan` disclaimer.

## Catatan data dan risiko

- Daftar PTN diambil dari arsip halaman resmi SNPMB; halaman live `sidata-ptn.snpmb.id` sedang mengarah ke SSO/404 saat pengecekan.
- Daftar prodi PTN baru berasal dari mirror CSV pihak ketiga yang mengklaim data SNPMB 2026; nama telah dinormalisasi dan sebaiknya diverifikasi ulang jika ada pembaruan resmi.
- Rujukan Skuling adalah estimasi pihak ketiga yang dapat berubah/tidak dapat diverifikasi ke SNPMB; sudah ditandai `estimasi` dan tidak boleh ditampilkan sebagai passing grade resmi.
- Rujukan UNESA resmi tetapi berupa statistik peserta lolos, bukan ambang kelulusan; jangan menafsirkannya sebagai jaminan kelulusan.
- Klarifikasi pelabelan dan aturan SNBP pihak ketiga ada di [0020](./0020-kebijakan-provenance-rujukan.md).
- Tidak ada data pribadi pengguna yang disimpan; tidak ada perubahan rate limiting.
