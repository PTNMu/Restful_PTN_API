# 0020 - Kebijakan Provenance Rujukan Resmi, Estimasi, dan SNBP

## Konteks

Pengguna mengklarifikasi aturan pelabelan rujukan:

- Data yang memang resmi tetap berstatus `resmi`.
- Data pihak ketiga tetap boleh dipakai, tetapi wajib berstatus `estimasi` dengan keterangan dan sumber yang jelas.
- SNBP: jika data memang belum tersedia, biarkan kosong/tidak tersedia; jika nanti ada data dari pihak ketiga, boleh digunakan dengan status `estimasi`.

## Aturan provenance

- `status: "resmi"` hanya untuk sumber resmi kampus/SNPMB; `catatan` wajib menjelaskan bahwa angka bukan passing grade resmi bila relevan.
- `status: "estimasi"` untuk data pihak ketiga atau perkiraan; `catatan` wajib menyebut pihak ketiga dan bahwa data bukan data resmi kampus/SNPMB.
- Setiap rujukan wajib memiliki `sumber` berupa URL dan `diakses_pada` berformat `YYYY-MM-DD`; API mengembalikan `status`, `sumber`, `diakses_pada`, dan `catatan` pada setiap referensi perbandingan.
- SNBP saat ini belum memiliki rujukan (0 entri) dan tidak diisi dengan angka karangan. Jika nanti tersedia data SNBP dari pihak ketiga, entri tersebut harus memakai `status: "estimasi"` sampai ada sumber resmi.

## Perubahan

- `data/seed.json`:
  - 119 rujukan UNESA tetap `status: "resmi"`; `catatan` diperjelas menjadi data resmi kampus UNESA dan bukan passing grade resmi SNPMB.
  - 282 rujukan Skuling tetap `status: "estimasi"`; `catatan` diperjelas bahwa data berasal dari pihak ketiga (Skuling), bukan data resmi kampus maupun SNPMB.
  - Tidak ada perubahan nilai metrik, sumber, atau status.
- `src/tests/provenance.rs`: test memastikan UNESA berstatus `resmi` dengan keterangan sumber resmi kampus, dan semua rujukan Skuling berstatus `estimasi` dengan keterangan pihak ketiga.

## Dampak

- Pengguna/frontend dapat membedakan data resmi kampus (UNESA) dan estimasi pihak ketiga (Skuling) langsung dari `status`, `sumber`, dan `catatan`.
- SNBP tetap mengembalikan `status_referensi: "belum_tersedia"` sampai ada rujukan yang layak.
- Tidak ada perubahan kontrak endpoint maupun skema database.
