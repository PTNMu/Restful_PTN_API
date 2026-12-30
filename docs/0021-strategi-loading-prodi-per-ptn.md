# 0021 - Strategi Loading Prodi per PTN

## Konteks

Total prodi nasional mencapai 5.106 entri. Jika frontend memuat `GET /ptn/prodi` tanpa filter di halaman awal, payload besar (~741 KB) dan frontend ikut memproses prodi dari kampus lain. Pengguna menyarankan frontend menampilkan prodi berdasarkan kampus yang dipilih agar lebih ringan.

## Perubahan

- Panduan frontend (`docs/0013-panduan-integrasi-frontend.md`) ditambah alur loading:
  1. `GET /ptn` / `GET /ptn?nama=...` untuk memilih kampus.
  2. `GET /ptn/{id}/prodi` untuk mengambil prodi kampus terpilih saja.
  3. Detail dan `bandingkan` hanya saat prodi dipilih.
  4. `GET /ptn/prodi?nama=...` hanya untuk pencarian lintas kampus.
- Query rujukan pada `GET /ptn/{id}/prodi` sekarang dibatasi ke `ptn_id` kampus tersebut (`db::rujukan::rujukan_terbaru` dan `metrik_rujukan_terbaru` menerima filter `ptn_id`), sehingga data rujukan kampus lain tidak ikut diambil.
- Pencarian lintas kampus tetap memakai filter `ptn_id = None` dengan cakupan global.
- Test `src/tests/scope.rs` memastikan rujukan terbaru per PTN hanya mengembalikan prodi dan metrik milik PTN tersebut.

## Dampak

- Bentuk respons tidak berubah.
- `GET /ptn/{id}/prodi` tetap hanya mengembalikan prodi milik kampus yang diminta; beban query rujukan juga lebih kecil.
- `GET /ptn/prodi` tanpa filter masih mengembalikan semua prodi (pagination tetap ditunda), jadi frontend disarankan tidak memakainya untuk tampilan awal.
