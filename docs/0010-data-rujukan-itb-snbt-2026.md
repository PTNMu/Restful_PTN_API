# 0010 - Data Rujukan ITB SNBT 2026

> **Status:** Digantikan oleh [0011](./0011-data-resmi-rumpun-dan-provenance.md). 50 rujukan Skuling sudah dihapus karena merupakan estimasi pihak ketiga dan tidak bisa diverifikasi ke sumber resmi.

## Konteks

Mengisi `rujukan` pertama untuk prodi ITB berdasarkan tiga tautan yang diberikan pengguna:

1. `kampusimpian.com/rata-rata-nilai-raport-snmptn-itb/`
   - Hanya berisi rata-rata nilai rapor per **fakultas/sekolah** (bukan per prodi), metode tidak transparan, dan sebagian label kampus meragukan.
   - Tidak dipakai.
2. `skuling.id/jurusan/kampus/itb/`
   - Estimasi skor minimum UTBK SNBT 2026 per prodi (53 entri, termasuk 3 prodi PSDKU Cirebon).
   - Halaman menyatakan angka berasal dari laporan skor peserta yang lulus dan **bukan passing grade resmi SNPMB**.
   - Dipakai untuk 50 prodi ITB yang ada di direktori, disimpan sebagai metrik `skor_total`.
3. `analitica.id/tools/daya-tampung/kampus/institut-teknologi-bandung`
   - Data resmi SNPMB berupa daya tampung dan keketatan, bukan skor.
   - Tidak dipakai karena belum ada metrik daya tampung/keketatan di skema `rujukan_metrik`.

## Perubahan

- Menambahkan 50 entri `rujukan` di `data/seed.json` untuk prodi ITB (id 1-50):
  - `jalur`: `snbt`
  - `tahun`: `2026`
  - `metrik`: `{ "skor_total": <estimasi> }`
  - `sumber`: URL halaman prodi Skuling masing-masing
  - `catatan`: "Estimasi skor minimum SNBT 2026 dari laporan peserta yang lulus (Skuling); bukan passing grade resmi SNPMB."

## Pemetaan nama yang disesuaikan

| Nama di seed ITB | Nama di Skuling |
| --- | --- |
| Informatika | Teknik Informatika |
| Aktuaria | Ilmu Aktuaria |
| Teknik Geodesi dan Geomatika | Teknik Geodesi |
| Manajemen Rekayasa Industri | Manajemen Rekayasa |
| Sains dan Teknologi Farmasi | Farmasi |
| Farmasi Klinik dan Komunitas | Farmasi Klinis |
| Teknik dan Pengelolaan Sumber Daya Air | Teknik Sumber Daya Air |
| Teknik Pangan | Teknologi Pangan |
| Seni Rupa | Seni Rupa Murni |
| Rekayasa Pertanian | Teknik Pertanian |
| Teknologi Pascapanen | Teknologi Pasca Panen |
| Rekayasa Infrastruktur Lingkungan | Teknik Lingkungan (skor 675) |
| Teknik Lingkungan | Teknik Lingkungan (skor 693) |

Tiga entri Skuling yang tidak dipakai karena tidak ada di direktori: Teknik Industri Cirebon, Perencanaan Wilayah dan Kota Cirebon, Kriya Cirebon.

## Dampak

- `GET /ptn/2/prodi?jalur=snbt` menampilkan rujukan SNBT 2026 untuk 50 prodi ITB.
- `GET /ptn/{id}/prodi/{prodi_id}` menampilkan riwayat rujukan tersebut.
- Prodi PTN lain dan jalur SNBP masih `"rujukan": []`.

## Cara verifikasi

```bash
cargo test
cargo run
```

Cek `GET /ptn/2/prodi?jalur=snbt` dan `GET /ptn/2/prodi/1`.

## Catatan data

- Angka adalah estimasi pihak ketiga, bukan data resmi SNPMB/ITB; lihat `catatan` pada setiap rujukan.
- Risiko akurasi dan ketentuan penggunaan data pihak ketiga perlu ditinjau ulang sebelum produksi.
- Data SNBP belum diisi karena sumber yang diberikan belum menyediakan angka per prodi yang bisa dipertanggungjawabkan.
