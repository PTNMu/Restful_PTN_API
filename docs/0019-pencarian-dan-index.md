# 0019 - Pencarian PTN/Prodi dan Index FTS

## Konteks

Daftar PTN sudah mencakup 146 PTN dan `GET /ptn/prodi` mengembalikan 5.106 prodi jika tanpa filter (~741 KB). Pagination sengaja ditunda; pengguna meminta fitur pencarian dan index agar pencarian tetap cepat tanpa bergantung pada pagination. Pencarian prodi sudah ada (`GET /ptn/prodi?nama=`), tetapi daftar PTN belum bisa dicari.

## Perubahan

- `GET /ptn` mendapat query opsional `?nama=` untuk mencari nama PTN secara case-insensitive substring.
- `GET /ptn/prodi?nama=` tetap dipertahankan dengan perilaku yang sama.
- Tambah index pencarian SQLite FTS5 trigram:
  - `ptn_fts` untuk `ptn.nama`
  - `prodi_fts` untuk `prodi.nama`
  - Trigger insert/update/delete menjaga index tetap sinkron; migrasi menjalankan `rebuild` untuk database yang sudah berisi data.
- Pencarian minimal 3 karakter memakai `MATCH` pada index FTS; pencarian 1-2 karakter memakai fallback `LIKE` karena trigram FTS membutuhkan minimal 3 karakter.
- Tambah index `idx_prodi_jenjang` pada `prodi(jenjang)`.
- `GET /ptn` tetap mengembalikan hasil urut `id ASC`; `GET /ptn/prodi` tetap urut nama PTN lalu nama prodi.
- Perubahan pencarian ini tidak mengubah metrik atau status `resmi`/`estimasi`; klarifikasi keterangan/sumber rujukan ada di [0020](./0020-kebijakan-provenance-rujukan.md). Data yang belum tersedia tetap tidak ditambahkan.

## Dampak

- `GET /ptn?nama=indonesia` hanya mengembalikan PTN yang namanya cocok.
- `GET /ptn/prodi?nama=kedokteran` dan pencarian substring lainnya tetap kompatibel.
- Tanpa pagination, pemanggil tetap dapat menerima seluruh prodi jika tidak memberi filter; gunakan `nama`/`jenjang`/`jalur` untuk mempersempit hasil.
- Ukuran database sedikit bertambah karena tabel FTS dan index.

## Verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Test baru di `src/tests/search.rs` mencakup pencarian PTN dan prodi lewat jalur FTS (>=3 karakter), fallback 1-2 karakter, serta query berisi tanda kutip.
