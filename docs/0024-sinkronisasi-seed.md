# 0024 - Semantik Seed Authoritative dan Rekonsiliasi Database

## Konteks / issue terkait

Issue #12 (`[Bug] Tentukan sinkronisasi entri yang dihapus dari seed.json`). `load_seed` di `src/db/seed/mod.rs` sebelumnya hanya melakukan upsert saat startup (`src/main.rs`), sehingga entri yang dicabut dari `data/seed.json` tetap tertinggal di database yang sudah ada.

## Keputusan: seed adalah sumber kebenaran penuh

`data/seed.json` dinyatakan **authoritative** untuk seluruh database aplikasi. Database SQLite bukan penyimpanan data independen, melainkan **state turunan** yang dibangun ulang dari seed setiap startup. Tidak ada penulisan data pengguna/runtime: seluruh endpoint lain bersifat baca, dan `POST .../bandingkan` stateless tanpa menyimpan nilai.

Batas pengelolaan: seluruh 12 tabel dari `src/db/migrations.rs` dikelola seed (`ptn`, `prodi`, `rumpun`, `prodi_rumpun`, `rumpun_data`, `rumpun_data_metrik`, `prodi_data`, `prodi_data_metrik`, `rujukan`, `rujukan_metrik`, `sumber_belajar`, `sumber_belajar_topik`). Saat ini tidak ada tabel di luar kelolaan seed. Jika kelak ada tabel non-seed, tabel itu **tidak boleh** masuk daftar penghapusan dan perlu strategi retensi tersendiri.

## Perubahan yang dilakukan

- `src/db/seed/mod.rs`: setelah validasi seed berhasil, `load_seed` membuka satu transaksi, menghapus ke-12 tabel secara berurutan dari anak ke induk, lalu menjalankan upsert yang sudah ada dan `commit`.
- Penghapusan memakai daftar pernyataan SQL literal yang tetap (`&'static str`), bukan string dinamis, dalam satu transaksi yang sama dengan upsert.
- `src/tests/seed_sync.rs`: test integrasi untuk seed yang diperbarui, entri yang dihapus, tidak ada relasi/metrik yatim, serta seed tidak valid/tidak ada yang tidak menghapus data lama.

## Dampak

- **Tidak ada perubahan API.** Perubahan data/seed kini langsung tercermin di database setelah restart.
- Transaksi menjamin rekonsiliasi atomik: jika upsert gagal di tengah, seluruh penghapusan ikut di-rollback dan database lama tetap utuh.
- Validasi gagal sebelum transaksi dimulai → database tidak disentuh. File seed tidak ditemukan → peringatan dan database tidak disentuh (tidak dikosongkan).
- ID `AUTOINCREMENT` pada `rumpun_data`, `prodi_data`, `rujukan` dapat berubah antar restart bila isi seed berubah; ID ini tidak diekspos melalui API.
- Seluruh baris ditulis ulang setiap startup (biaya sebanding dengan upsert penuh yang sudah ada).

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Reproduksi manual dengan database yang sama:

1. Jalankan aplikasi dengan seed berisi satu entri, lalu matikan.
2. Hapus entri tersebut dari `data/seed.json`.
3. Jalankan ulang aplikasi dengan `DATABASE_URL` yang sama.
4. Cek `GET /ptn` / `GET /ptn/prodi`: entri lama tidak muncul lagi.

## Catatan keamanan/data

- Aturan provenance (`status`, `sumber`, `diakses_pada`, `catatan`) tetap divalidasi sebelum transaksi oleh `validate_seed`.
- Karena seluruh data berasal dari seed, koreksi atau penghapusan di `data/seed.json` adalah satu-satunya cara mengubah data produksi; pastikan perubahan seed sudah tervalidasi (`cargo test` memuat `seed_aktual_valid`) sebelum deploy.
