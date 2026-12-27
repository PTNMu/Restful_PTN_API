# 0006 - Data Awal PTN & Prodi

## Konteks

Data rujukan masih kosong. Mulai mengisi direktori PTN dan prodi dari sumber resmi sebelum menambah endpoint pencarian.

## Perubahan

- Menambahkan 4 PTN: Universitas Indonesia (id 1), Institut Teknologi Bandung (id 2), IPB University (id 3), Universitas Brawijaya (id 4).
- Menambahkan prodi jenjang S1 di `data/seed.json`:
  - ITB: 50 prodi, sumber https://itb.ac.id/program-studi-sarjana (diakses 27 Desember 2026).
  - IPB University: 46 prodi, sumber https://panduansupport.ipb.ac.id/ProgramStudi/Sarjana/S1 dan https://www.ipb.ac.id/page/program-studi-sarjana/ (diakses 27 Desember 2026).
  - Universitas Brawijaya: 77 prodi, sumber https://www.ub.ac.id/id/academic/undergraduate-academic-program/ (diakses 27 Desember 2026; halaman diperbarui 26 April 2024).
- `rujukan` sengaja masih kosong; angka rujukan SNBP/SNBT belum ada sumbernya.

## Dampak

- `GET /ptn` menampilkan 4 PTN.
- `GET /ptn/2/prodi`, `GET /ptn/3/prodi`, `GET /ptn/4/prodi` menampilkan prodi tanpa rujukan.
- `GET /ptn/1/prodi` masih kosong (prodi UI belum diisi).

## Cara verifikasi

```bash
cargo run
```

Lalu cek `GET /ptn`, `GET /ptn/2/prodi`, `GET /ptn/3/prodi`, `GET /ptn/4/prodi`.

## Catatan data

- Halaman resmi UI memblokir akses otomatis; halaman UGM mencampur semua jenjang dalam 10 halaman. UGM diganti IPB University dan ditambah Universitas Brawijaya agar sumber prodi rapi per jenjang.
- Header halaman ITB menyebut "53 Program Studi Sarjana", sedangkan daftar yang tampil berisi 50 prodi; data mengikuti daftar yang tampil.
- Daftar UB memuat program PSDKU Kediri dengan nama bersuffix "(PSDKU Kediri)".
