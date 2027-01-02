# 0015 - Panduan Deploy Hosting (Railway)

Status: Railway adalah hosting production yang dicatat proyek. Konfigurasi dashboard Railway, volume, dan status deploy live perlu diverifikasi langsung di project Railway.

Issue: #14.

## Konteks

API menggunakan Rust/Axum dan SQLite. Dockerfile di root membangun binary release, menyalin `data/seed.json`, dan menjalankan server pada `0.0.0.0` dengan port dari environment. Railway disebut sebagai hosting production di `docs/0022-ringkasan-pencapaian-dan-roadmap.md`.

## Deploy ke Railway

1. Pastikan perubahan sudah di-push ke branch `main` di `PTNMu/Restful_PTN_API`.
2. Di Railway, buat project dari repository GitHub tersebut dan pilih branch `main`.
3. Pastikan service menggunakan Dockerfile di root repository untuk build.
4. Aktifkan public networking/domain pada service.
5. Atur health check path ke `/ptn/health`.
6. Pastikan environment runtime memuat:

   | Env | Nilai / sumber | Catatan |
   |---|---|---|
   | `HOST` | `0.0.0.0` | Aplikasi harus menerima koneksi dari proxy |
   | `PORT` | Port yang disediakan Railway | Jangan mengunci ke port lokal; aplikasi memakai `8080` sebagai fallback |
   | `DATABASE_URL` | Lihat bagian SQLite di bawah | Path harus cocok dengan mount volume jika volume digunakan |

7. Deploy, lalu periksa build/runtime logs dan tunggu health check berhasil.

## SQLite dan persistensi

Tanpa volume persisten, file SQLite di filesystem container tidak boleh dianggap tahan terhadap redeploy atau penggantian instance. Aplikasi membuat ulang skema dan memuat `data/seed.json` saat startup.

Jika database harus bertahan antar-deploy:

1. Tambahkan Railway Volume pada service dan mount, misalnya, ke `/data`.
2. Set `DATABASE_URL=sqlite:/data/ptn.db?mode=rwc`.
3. Pastikan path mount tersedia dan service dapat menulis ke sana.

Jika tidak menggunakan volume, `DATABASE_URL=sqlite:/tmp/ptn.db?mode=rwc` dapat dipakai untuk database sementara; seed akan dimuat saat startup, tetapi perubahan database runtime tidak persisten. Periksa konfigurasi aktual service sebelum mengandalkan persistensi.

## Smoke test setelah deploy

Gunakan domain Railway yang aktif:

```bash
BASE=https://restfulptnapi-production.up.railway.app

curl -fsS "$BASE/ptn/health"
curl -fsS "$BASE/"
curl -fsS "$BASE/ptn"
curl -fsS "$BASE/api-docs/openapi.json"
curl -i "$BASE/ptn" | grep -i '^cache-control:'
```

Pastikan health check mengembalikan `200`, data PTN tersedia, dan endpoint GET data mengirim `Cache-Control: public, max-age=300`. Nilai isi data dan status deploy production perlu diverifikasi terhadap commit yang sedang aktif; panduan ini tidak membuktikan bahwa deploy live sudah memakai commit terbaru.

## Batas layanan

Kuota, harga, sleep/cold start, dan batas resource bergantung pada plan Railway dan dapat berubah. Periksa batas yang berlaku di dashboard Railway; jangan mengasumsikan uptime atau kapasitas tertentu hanya dari hasil benchmark lokal.

## Konfigurasi provider lain

`render.yaml` tetap ada sebagai konfigurasi alternatif untuk Render. Itu bukan konfigurasi deployment Railway dan tidak membuktikan bahwa service Render masih aktif. Jika proyek tidak lagi mendukung Render, hapus manifest tersebut melalui issue terpisah setelah dipastikan tidak digunakan.

## Verifikasi lokal dengan Docker

```bash
docker build -t ptn-rest-api .
docker run --rm -p 8080:8080 ptn-rest-api
curl -fsS http://127.0.0.1:8080/ptn/health
```

## Catatan keamanan/data

- Jangan memasukkan `.env` atau file database lokal ke image; `.dockerignore` mengecualikan keduanya.
- API tidak menyimpan nilai pengguna; endpoint perbandingan tetap stateless.
- Aplikasi tidak menerapkan rate limiting berbasis IP. Jika kontrol abuse diperlukan, gunakan fasilitas platform/WAF; dokumentasikan perubahan kebijakan sebelum menambah autentikasi atau kuota.
