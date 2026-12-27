# 0007 - Pencarian dan Filter Prodi

## Konteks

Data awal prodi sudah tersedia lintas PTN. Sebelumnya prodi hanya bisa diambil per PTN tanpa filter jenjang, dan belum ada pencarian lintas PTN.

## Perubahan

- Endpoint baru `GET /ptn/prodi` dengan query opsional:
  - `nama`: pencarian nama prodi (case-insensitive, substring).
  - `jenjang`: filter jenjang (case-insensitive, mis. `S1`, `D4`).
  - `jalur`: filter rujukan yang ditampilkan (`snbp` / `snbt`); nilai lain ditolak 400.
- `GET /ptn/{id}/prodi` mendapat filter opsional `?jenjang=`.
- Respons prodi menyertakan `ptn_nama` agar hasil pencarian lintas PTN jelas asal kampusnya.
- Saat filter `jalur` dipakai, prodi tetap tampil meskipun belum punya rujukan untuk jalur tersebut; array `rujukan` hanya berisi rujukan jalur yang diminta.

## Dampak

- Bentuk respons `GET /ptn/{id}/prodi` bertambah field `ptn_nama` (aditif).
- Pencarian `nama` kosong mengembalikan semua prodi yang cocok dengan filter jenjang.
- Query rujukan saat ini mengambil rujukan terbaru lalu mencocokkan per prodi di memori; cukup untuk data awal, perlu dipersempit saat data rujukan membesar.

## Cara verifikasi

```bash
cargo test
cargo run
```

Lalu cek:

- `GET /ptn/prodi?nama=informatika`
- `GET /ptn/prodi?nama=informatika&jenjang=S1`
- `GET /ptn/2/prodi?jenjang=S1`
- `GET /ptn/prodi?jalur=mandiri` (harus 400)

## Catatan data

- Filter jenjang tidak memakai whitelist agar jenjang baru (D3/D4/S2/S3) bisa ditambahkan tanpa mengubah kode.
