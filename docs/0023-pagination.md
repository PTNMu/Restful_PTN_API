# 0023 - Pagination Daftar Prodi

## Konteks / issue terkait

Issue #13 (`[Feature] Tambahkan pagination pada daftar prodi`). Sebelum perubahan ini, `GET /ptn/prodi` tanpa filter mengembalikan seluruh 5.106 prodi (~741 KB) dan `GET /ptn/{id}/prodi` mengembalikan seluruh prodi satu kampus. Keduanya memakai `fetch_all` di `src/db/ptn.rs`, sementara pengambilan rujukan terbaru di `src/services/ptn.rs` bersifat global untuk pencarian lintas kampus.

Keputusan arsitektur yang disetujui: offset/limit (`page`, `per_page`), envelope respons tunggal (perubahan kontrak yang didokumentasikan eksplisit), cakupan kedua endpoint daftar prodi, dan rujukan yang di-scope ke `prodi_id` pada halaman aktif. `/ptn` tidak dipaginasikan (146 PTN, dipakai untuk dropdown).

## Perubahan yang dilakukan

- `src/models/paginasi.rs`: konstanta `PER_PAGE_DEFAULT = 20`, `PER_PAGE_MAKS = 100`, dan `PaginationMeta` (`page`, `per_page`, `total`, `total_pages`, `has_next`).
- `src/models/prodi.rs`: `ProdiPage { data, pagination }`.
- `src/services/paginasi.rs`: validasi `page >= 1` dan `1 <= per_page <= 100`, perhitungan `offset`, `limit`, dan metadata halaman.
- `src/db/ptn.rs`: `cari_prodi` dan `prodi_by_ptn` menerima `limit`/`offset`, mengembalikan `(rows, total)` dari query `COUNT(*)` dengan filter yang sama, serta menambahkan tie-breaker `p.id ASC` agar urutan stabil antar halaman.
- `src/db/rujukan.rs`: `rujukan_terbaru` dan `metrik_rujukan_terbaru` kini menerima `prodi_ids: &[i64]` dan memakai `sqlx::QueryBuilder` (bukan shortcut query global / per-PTN).
- `src/services/ptn.rs`: `cari_prodi` dan `list_prodi_by_ptn` memvalidasi pagination, meneruskan filter ke DB, lalu melengkapi rujukan hanya untuk prodi pada halaman tersebut.
- `src/routes/ptn.rs` dan `src/app.rs`: parameter `page`/`per_page` dan schema `ProdiPage`/`PaginationMeta` pada OpenAPI.
- Test: `src/tests/paginasi.rs` (halaman pertama/berikutnya, batas akhir, kombinasi filter, rujukan per halaman, validasi 400), pembaruan `src/tests/ptn.rs`, `src/tests/search.rs`, `src/tests/scope.rs`, dan unit test `src/services/paginasi.rs`.
- `docs/0013-panduan-integrasi-frontend.md`: kontrak envelope, panduan fetch bertahap, dan tipe TypeScript baru.

## Dampak (API)

**Breaking change pada `GET /ptn/prodi` dan `GET /ptn/{id}/prodi`:** respons berubah dari array `ProdiDenganRujukan` menjadi objek `ProdiPage`. Klien yang mengasumsikan array harus diperbarui.

Parameter baru (opsional):

| Parameter | Aturan | Default |
|---|---|---|
| `page` | bilangan bulat `>= 1` | `1` |
| `per_page` | bilangan bulat `1..=100` | `20` |

Filter `nama`, `jenjang`, `jalur` berlaku sebelum pagination dan memengaruhi `total`. `jalur` tetap hanya memilih rujukan, bukan menyaring prodi. Halaman di luar `total_pages` mengembalikan `200` dengan `data: []`. Parameter di luar rentang atau bukan angka mengembalikan `400`.

Contoh:

```json
{
  "data": [
    { "id": 221, "ptn_id": 1, "ptn_nama": "Universitas Indonesia", "nama": "Akuntansi", "jenjang": "S1", "rujukan": [] }
  ],
  "pagination": { "page": 1, "per_page": 20, "total": 5106, "total_pages": 256, "has_next": true }
}
```

Tidak ada perubahan data/seed atau konfigurasi. Header `Cache-Control: public, max-age=300` tetap berlaku per URL termasuk query string.

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
curl "http://localhost:8080/ptn/prodi?per_page=2&page=2"
curl "http://localhost:8080/ptn/1/prodi?jenjang=S1&per_page=20"
curl -i "http://localhost:8080/ptn/prodi?page=0"
```

## Catatan keamanan/data

- Provenance rujukan tidak berubah: `status`, `sumber`, `diakses_pada`, `catatan`, dan `metrik` tetap mengikuti aturan di `docs/0020-kebijakan-provenance-rujukan-resmi.md`.
- Query dinamis `IN (...)` dibangun dengan `sqlx::QueryBuilder` dan `push_bind`, sehingga nilai `prodi_ids` selalu terikat sebagai parameter, bukan string SQL.
- `per_page` dibatasi maksimal 100 untuk menghindari respons besar dan penyalahgunaan resource.
