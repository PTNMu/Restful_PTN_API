# 0008 - Refactor SOC: Routes, Services, DB

## Konteks

`src/routes/ptn.rs` sebelumnya mencampur routing, validasi, query SQL, dan penyusunan respons. Folder `routes/` seharusnya hanya mengurus lapisan HTTP agar alur kode mudah dibaca.

## Perubahan

- `src/routes/ptn.rs` sekarang hanya berisi:
  - definisi router,
  - struct query HTTP (`ProdiQuery`, `CariQuery`),
  - handler tipis yang memanggil service dan mengembalikan JSON,
  - anotasi OpenAPI.
- `src/services/ptn.rs` menangani logika aplikasi:
  - validasi `jalur`,
  - pengecekan PTN tidak ditemukan,
  - penyusunan prodi + rujukan terbaru per jalur.
- `src/db/ptn.rs` menangani akses data:
  - query SQL daftar PTN, pencarian prodi, prodi per PTN,
  - query rujukan dan metrik terbaru.
- `src/app.rs` menambahkan `routes::ptn::cari_prodi` ke daftar path OpenAPI (sebelumnya terlewat).

## Dampak

- Perilaku endpoint tidak berubah.
- Swagger/OpenAPI kini juga memuat `GET /ptn/prodi`.
- Alur baca kode: `routes/` (HTTP) → `services/` (logika) → `db/` (SQL).

## Cara verifikasi

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Cek `GET /api-docs/openapi.json` memuat `/ptn`, `/ptn/health`, `/ptn/prodi`, `/ptn/{id}/prodi`.

## Catatan

- Test endpoint dipindahkan ke `src/tests/` (`health.rs`, `ptn.rs`) agar folder `routes/` hanya berisi routing/handler dan tidak memuat setup query SQL.
- Query rujukan masih memakai `shortcut:` yang sama (ambil rujukan terbaru lalu cocokkan di memori).
