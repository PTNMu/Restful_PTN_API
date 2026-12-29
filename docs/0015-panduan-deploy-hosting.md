# 0015 - Panduan Deploy Hosting (Render)

Status: konfigurasi siap; deploy pertama dilakukan dari dashboard Render.

## Konteks

Data `rujukan` masih kosong, jadi fokus berikutnya adalah menaikkan API ke hosting agar alur frontend dan endpoint bisa dicoba dari internet. API ini hanya membaca seed dan tidak menyimpan data user, sehingga belum butuh database persisten berbayar.

## Perubahan

- `Dockerfile`: build multi-stage Rust, image runtime `debian:bookworm-slim`, menyalin binary dan `data/seed.json`.
- `.dockerignore`: mengecualikan `target`, `.git`, `docs`, `.env`, dan file database lokal.
- `render.yaml`: Blueprint Render free web service (Docker) dengan health check `/ptn/health`.
- Rate limit memakai `SmartIpKeyExtractor` agar di belakang reverse proxy Render/Cloud Run limit dihitung per IP dari `X-Forwarded-For`, bukan global per IP proxy.

## Konfigurasi runtime

| Env | Nilai container | Catatan |
|---|---|---|
| `HOST` | `0.0.0.0` | Wajib agar bisa diakses proxy platform |
| `PORT` | `8080` | Render mengisi `PORT` sendiri; aplikasi membaca env ini |
| `DATABASE_URL` | `sqlite:/tmp/ptn.db?mode=rwc` | Ephemeral; migrasi + seed dijalankan setiap startup |
| `RATE_LIMIT_PER_SECOND` | default `2` | Interval replenish per IP |
| `RATE_LIMIT_BURST` | default `30` | Jumlah request awal per IP |

Karena SQLite bersifat ephemeral, setiap cold start/restart membuat database baru dari `data/seed.json`. Data user tidak disimpan, jadi tidak ada data yang hilang. Jika nanti butuh data persisten, tambahkan Render Disk dan arahkan `DATABASE_URL` ke path disk.

## Deploy ke Render

1. Pastikan perubahan hosting sudah di-push ke branch yang akan di-deploy.
   - Saat dokumen ini dibuat, branch aktif lokal adalah `data/fix`; branch default remote `main` tertinggal.
   - Render Blueprint memakai branch dari repo yang dipilih saat setup; pilih `data/fix` atau merge ke `main` terlebih dahulu.
2. Buka Render Dashboard → **New** → **Blueprint**.
3. Hubungkan repository GitHub `PTNMu/Restful_PTN_API`.
4. Pilih branch yang berisi `render.yaml`, lalu Apply.
   - Blueprint membuat web service `ptn-rest-api` dengan runtime Docker, plan Free, region Singapore.
5. Tunggu build image selesai. Render build Rust release bisa memakan beberapa menit pada deploy pertama.
6. Buka URL service, misalnya `https://ptn-rest-api.onrender.com` (nama bisa mendapat suffix jika sudah dipakai).
7. Cek health, root, dan Swagger:
   - `GET /ptn/health`
   - `GET /`
   - `GET /docs`
   - `GET /api-docs/openapi.json`

### Smoke test setelah deploy

```bash
BASE=https://ptn-rest-api.onrender.com

curl -fsS "$BASE/ptn/health"
curl -fsS "$BASE/ptn/1/prodi/221"
curl -fsS -X POST "$BASE/ptn/1/prodi/221/bandingkan" \
  -H 'content-type: application/json' \
  -d '{"jalur":"snbp","rata_rata_rapor":82.5}'
```

Response perbandingan saat ini diharapkan `200` dengan `status_referensi: "belum_tersedia"`, `posisi: null`, dan `fokus: []` karena `rujukan` belum diisi.

## Batasan free tier Render

- Service tidur setelah periode idle; request pertama setelah tidur terasa lambat (cold start + seed ulang).
- Resource kecil (0.1 CPU / 512 MB); cukup untuk API baca data ini, tetapi build release dan cold start bisa lambat.
- Tidak ada persistent disk di plan free; database ephemeral sesuai desain saat ini.
- URL `onrender.com` bisa berubah jika nama service sudah dipakai.

## Verifikasi lokal dengan Docker

```bash
docker build -t ptn-rest-api .
docker run --rm -p 8080:8080 ptn-rest-api
curl -fsS http://127.0.0.1:8080/ptn/health
```

## Catatan keamanan/data

- `.env` dan file `.db` tidak masuk build context/image.
- Tidak ada data pribadi/nilai user yang disimpan; request perbandingan stateless.
- `SmartIpKeyExtractor` membaca header proxy; hanya cocok karena aplikasi dipublikasikan lewat reverse proxy platform. Rate limit tetap bersifat best-effort, bukan kontrol keamanan utama.
- Swagger UI tetap aktif di `/docs`; nonaktifkan nanti jika API sudah stabil dan dokumentasi publik dipindah.
