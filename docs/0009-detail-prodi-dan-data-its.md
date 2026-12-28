# 0009 - Detail Prodi & Data ITS

## Konteks

- Daftar prodi hanya menampilkan rujukan terbaru per jalur; belum ada endpoint untuk melihat seluruh riwayat rujukan satu prodi.
- Direktori PTN baru berisi 4 kampus; ITS memiliki halaman program studi resmi yang rapi dan bisa diakses.

## Perubahan

- Endpoint baru `GET /ptn/{id}/prodi/{prodi_id}`:
  - mengembalikan detail satu prodi,
  - berisi seluruh `rujukan` historis (semua jalur & tahun), urut `jalur ASC, tahun DESC`,
  - 404 jika prodi tidak ada atau bukan milik PTN tersebut.
- Lapisan kode tetap SOC:
  - route: `src/routes/ptn.rs` (`detail_prodi`),
  - logika: `src/services/ptn.rs` (`detail_prodi`, helper penyusun rujukan),
  - query: `src/db/ptn.rs` (`detail_prodi`, `rujukan_prodi`, `metrik_prodi`).
- Menambahkan PTN id 5: **Institut Teknologi Sepuluh Nopember (ITS)** dengan 47 prodi S1 di `data/seed.json` (id prodi 174-220), sumber:
  - https://www.its.ac.id/program-studi
  - https://its.ac.id/admission/sarjana/
  - Diakses 28 Desember 2026.

## Dampak

- Total direktori: 5 PTN, 220 prodi S1.
- `rujukan` tetap kosong; detail prodi akan menampilkan `"rujukan": []` sampai data rujukan diisi.
- Respons detail menyediakan data mentah untuk dropdown jalur/tahun di frontend nanti.

## Cara verifikasi

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Cek:

- `GET /ptn/5/prodi` → 47 prodi
- `GET /ptn/5/prodi/174` → detail prodi pertama ITS
- `GET /ptn/1/prodi/1` → 404 (prodi ITB bukan milik UI)

## Catatan data

- Hanya prodi S1 reguler yang dimasukkan (47, sesuai keterangan halaman admisi ITS); kelas IUP dan D4 belum dimasukkan.
- Program studi UI masih kosong karena situs resminya memblokir akses otomatis.
