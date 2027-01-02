# 0022 - Ringkasan Pencapaian, Kekurangan, dan Roadmap

Dokumen ini adalah ringkasan serah terima proyek per 2026-12-30 untuk pengembangan lanjutan dan bahan dokumentasi web (misalnya Astro). Detail perubahan per slice tetap ada di dokumen `0001`-`0021`.

## 1. Ringkasan proyek

PTNMu adalah REST API publik untuk data PTN/prodi peserta SNPMB di Indonesia dengan prinsip **provenance-first**:

- Hanya jalur **SNBP** dan **SNBT**; jalur Mandiri tidak termasuk.
- Setiap angka rujukan wajib memiliki `status` (`resmi`/`estimasi`), `sumber`, `diakses_pada` (`YYYY-MM-DD`), dan opsional `catatan`.
- Perhitungan deterministik, tanpa AI/LLM, tanpa menyimpan nilai atau data pribadi pengguna, dan bukan jaminan kelulusan.
- Acuan resmi tetap `snpmb.id` dan pengumuman kampus masing-masing.

Stack:

- Rust monolith: Axum + Tokio + SQLx (SQLite).
- Dokumentasi API: utoipa + Swagger UI (`/docs`, `/api-docs/openapi.json`).
- Hosting publik: Railway Free, auto-deploy dari GitHub `PTNMu/Restful_PTN_API` branch `main`.
- URL live: `https://restfulptnapi-production.up.railway.app`.

Arsitektur:

- `src/routes/`: routing, handler HTTP, DTO request, anotasi OpenAPI.
- `src/services/`: validasi, logika bisnis, orkestrasi.
- `src/db/`: koneksi, migrasi SQL, query SQL, seed loader.
- `src/models/`: model request/response/seed.
- Setiap file di bawah `src/` dibatasi maksimal 300 baris (file terbesar saat ini 294 baris).
- Test integrasi endpoint ada di `src/tests/`.

## 2. Pencapaian saat ini

### A. Endpoint yang sudah tersedia

| Method | Path | Query | Fungsi |
|---|---|---|---|
| GET | `/` | - | Info API, docs, health, PTN |
| GET | `/ptn/health` | - | Health check |
| GET | `/ptn` | `nama` | Daftar/cari PTN, urut `id ASC` |
| GET | `/ptn/prodi` | `nama`, `jenjang`, `jalur` | Cari prodi lintas PTN |
| GET | `/ptn/{id}/prodi` | `jenjang`, `jalur` | Prodi satu PTN + rujukan terbaru per jalur |
| GET | `/ptn/{id}/prodi/{prodi_id}` | - | Detail prodi + rumpun + data resmi + riwayat rujukan |
| GET | `/ptn/{id}/rumpun` | - | Rumpun/fakultas + prodi + data resmi |
| POST | `/ptn/{id}/prodi/{prodi_id}/bandingkan` | body JSON | Bandingkan nilai SNBP/SNBT dengan rujukan; saran belajar khusus SNBT |

Perilaku penting:

- `/ptn?nama=` mencari nama PTN case-insensitive substring.
- `/ptn/prodi?nama=` mencari nama prodi case-insensitive substring, opsional filter `jenjang` dan `jalur`.
- `jalur` hanya `snbp`/`snbt`; nilai lain `400`.
- `bandingkan` selalu mengembalikan `status_referensi`, `nilai_user`, `referensi`, `posisi`, `selisih`, `fokus`, dan `catatan`.
- Jika rujukan belum tersedia: `200`, `status_referensi: "belum_tersedia"`, `posisi: null`, `fokus: []`, tanpa klaim kurang/lebih.
- SNBP hanya membandingkan `rata_rata_rapor`; tidak ada `nilai_mapel` dan `fokus` selalu kosong.
- SNBT memilih maksimal 3 subtes dengan gap negatif terbesar; setiap fokus maksimal 2 sumber belajar terkurasi.
- Metrik literasi SNBT year-aware: `literasi_bahasa_indonesia` s.d. 2026, `literasi_ilmu_pengetahuan` mulai 2027.

### B. Data yang sudah masuk (`data/seed.json`)

| Data | Jumlah | Keterangan |
|---|---:|---|
| PTN | 146 | Seluruh peserta SNPMB 2026: 76 PTN akademik, 44 PTN vokasi, 26 PTKIN |
| Prodi | 5.106 | S1 3.831, D4 747, D3 528 |
| Rumpun | 18 | Data rumpun ITB |
| Pemetaan prodi-rumpun | 50 | Relasi `prodi_rumpun` |
| Data resmi rumpun | 54 | ITB 2026 |
| Data resmi prodi | 260 | UI 65 prodi S1 (4 baris per prodi) |
| Rujukan SNBT | 401 | 2026, seluruhnya hanya metrik `skor_total` |
| — UNESA | 119 | `status: "resmi"`; rataan skor UTBK peserta lolos, bukan passing grade SNPMB |
| — Skuling | 282 | `status: "estimasi"`; UI 64, ITB 50, IPB 45, UB 76, ITS 47 |
| Rujukan SNBP | 0 | Belum tersedia |
| Sumber belajar | 5 | Katalog awal terkurasi |

Detail data:

- ID PTN 1-5 dipertahankan (UI, ITB, IPB University, UB, ITS); ID 6-146 ditambahkan alfabetis berdasarkan nama ternormalisasi.
- ID prodi 1-285 dipertahankan; 4.821 prodi baru ditambahkan untuk 140 PTN baru dari mirror CSV `snpmb-insight` (bukan data resmi terverifikasi).
- Universitas Terbuka ada di daftar PTN, tetapi belum memiliki baris prodi.
- Nama PTN diambil dari arsip resmi SNPMB; direktori prodi baru berasal dari mirror pihak ketiga.
- Rujukan Skuling yang tidak bisa dipetakan ke direktori dilewati: UI `Bisnis Islam`, IPB `Sosiologi`, UB `Teknologi Bioproses`.
- Semua rujukan sudah dilengkapi `sumber`, `diakses_pada`, `status`, dan `catatan` yang membedakan data resmi kampus (UNESA) dari estimasi pihak ketiga (Skuling).

Sumber utama:

- Daftar PTN: arsip resmi SNPMB `https://web.archive.org/web/20261102032505id_/https://snpmb.id/proxy-ptn-sn.php`
- Direktori prodi baru: `https://raw.githubusercontent.com/ghalyrizqi/snpmb-insight/main/public/snpmb_prodi.csv`
- UNESA: `https://admisi.unesa.ac.id/page/daftar-nilai-utbk-lolos-unesa-tahun-2026`
- Skuling: `https://skuling.id/jurusan/kampus/{ui,itb,ipb,ub,its}/`

### C. Pencarian dan index

- `GET /ptn?nama=` dan `GET /ptn/prodi?nama=` memakai SQLite FTS5 trigram untuk query minimal 3 karakter.
- Tabel FTS: `ptn_fts` dan `prodi_fts`; trigger insert/update/delete menjaga sinkronisasi; migrasi menjalankan `rebuild`.
- Query 1-2 karakter memakai fallback `LIKE` karena trigram membutuhkan minimal 3 karakter.
- Index `idx_prodi_jenjang` ditambahkan untuk filter jenjang.
- Endpoint `/ptn/{id}/prodi` membatasi query rujukan ke `ptn_id` tersebut; rujukan kampus lain tidak ikut diambil.
- Pencarian lintas kampus tetap memakai cakupan global (shortcut yang perlu ditinjau saat data rujukan membesar).

### D. Perbandingan dan saran belajar

- Request SNBP: `{ "jalur": "snbp", "rata_rata_rapor": 82.5 }`.
- Request SNBT: `{ "jalur": "snbt", "skor": { "skor_total": 650, ... } }`.
- Validasi metrik dan rentang; metrik asing/rentang salah ditolak `400`.
- Provenance rujukan dikembalikan di setiap respons perbandingan.
- Karena rujukan saat ini hanya menyimpan `skor_total`, `fokus` saran belajar belum bisa terisi dari data nyata.

### E. Cache, benchmark, dan kualitas

- Middleware `Cache-Control`:
  - GET publik sukses (`/`, `/ptn`, `/ptn/...`): `public, max-age=300`.
  - `/ptn/health`: `no-store`.
  - `POST .../bandingkan`: tidak di-cache.
- Skrip benchmark k6: `bench/k6-ptn.js`; dapat diatur via `BASE_URL`, `VUS`, `DURATION`, `SLEEP_SECONDS`.
- Benchmark lokal terakhir (sebelum fitur search FTS & scoped query, 10 VUs, 30 detik, `SLEEP_SECONDS=0.2`, database seed nasional):
  - 720 iterasi, 5.760 request, 190,40 req/detik, 0 error, check 100%.
  - mean 27,28 ms; median 7,33 ms; p90 97,21 ms; p95 106,45 ms; max 120,11 ms.
  - Threshold lulus (`http_req_failed < 1%`, `p(95) < 500 ms`).
  - Angka ini baseline lokal, bukan jaminan performa Railway.
- Verifikasi terakhir kode: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` → **47 test lulus**.
- 3000 request benchmark awal (sebelum data nasional) tercatat di `docs/0017-caching-dan-benchmark.md` sebagai baseline historis.

### F. Dokumentasi yang sudah ada

- `0001`-`0012`: slice awal, routing, data, refactor SOC, detail prodi, data resmi ITB/UI.
- `0013`: panduan integrasi frontend (termasuk strategi loading per PTN dan aturan provenance).
- `0014`: spesifikasi endpoint perbandingan dan saran belajar.
- `0015`: panduan deploy Railway; `render.yaml` dicatat sebagai konfigurasi alternatif yang status pemakaiannya perlu dikonfirmasi.
- `0016`: penghapusan rate limit IP.
- `0017`: Cache-Control dan benchmark.
- `0018`: data PTN nasional, urutan ID, rujukan estimasi.
- `0019`: pencarian PTN/prodi dan index FTS.
- `0020`: kebijakan provenance rujukan resmi/estimasi dan SNBP.
- `0021`: strategi loading prodi per PTN.
- `0022`: dokumen ringkasan ini.

## 3. Yang masih kurang / perlu dikembangkan

### A. Prioritas segera

1. **Pastikan deploy live Railway sudah memakai commit terakhir**
   - Push ke `main`, tunggu redeploy, lalu smoke test:
     - `GET /ptn` → 146 PTN urut id.
     - `GET /ptn?nama=indonesia` → 3 PTN.
     - `GET /ptn/prodi?nama=kedokteran` → 61 prodi.
     - `GET /ptn/115/prodi` → 119 prodi UNESA.
     - `POST /ptn/115/prodi/2476/bandingkan` SNBT → referensi UNESA `resmi` dengan disclaimer.
     - Cek header `Cache-Control`.
   - Dokumen ini belum memverifikasi kondisi production setelah commit terakhir.

2. **Benchmark ulang setelah fitur terbaru**
   - Jalankan `bench/k6-ptn.js` lagi setelah FTS search dan scoped query.
   - Tambahkan/ukur endpoint `/ptn?nama=` dan `/ptn/prodi?nama=` untuk membandingkan latency sebelum/sesudah index.
   - Uji juga worst-case `/ptn/prodi` tanpa filter (~741 KB) jika ingin tahu batas aman.

### B. Kekurangan data

1. **Direktori prodi baru belum terverifikasi resmi**
   - 4.821 prodi baru berasal dari mirror CSV pihak ketiga; nama, jenjang, dan pemetaan kampus perlu diverifikasi bertahap ke sumber resmi kampus/SNPMB.
   - Universitas Terbuka belum punya baris prodi.
   - Perlu audit duplikat, penulisan nama, dan konsistensi jenjang.

2. **Data resmi per prodi/rumpun belum lengkap**
   - `data_resmi` baru tersedia untuk UI (65 prodi S1) dan ITB (18 rumpun).
   - 144 PTN lain belum memiliki data resmi per prodi/rumpun.
   - Belum ada endpoint khusus daftar `data_resmi` per prodi; data UI saat ini diambil lewat detail prodi.

3. **Rujukan nilai masih terbatas**
   - SNBT 2026 hanya 401 prodi dan hanya `skor_total`; belum ada metrik per-subtes.
   - SNBP masih 0 rujukan.
   - Akibatnya saran fokus belajar SNBT belum bisa terisi; code path sudah ada tetapi menunggu data.
   - Rujukan UNESA adalah statistik rataan peserta lolos, bukan ambang resmi/passing grade.
   - Rujukan Skuling adalah estimasi pihak ketiga dan dapat berubah.
   - Data pihak ketiga SNBP yang dicek (Skuling dan beberapa situs lain) belum diimpor: Skuling tidak menyediakan SNBP, sumber lain saling bertentangan. Jika nanti dipilih sumber tertentu, wajib `status: "estimasi"` + sumber + catatan.
   - Endpoint prediksi `/ptn/predict` belum dibuat; menunggu aturan estimasi yang lebih jelas.

4. **Katalog sumber belajar masih minim**
   - Baru 5 sumber belajar awal; belum ada katalog lengkap per subtes/fokus.

### C. Kekurangan fitur/API

1. **Pagination sengaja ditunda**
   - `GET /ptn/prodi` tanpa filter masih mengembalikan seluruh 5.106 prodi (~741 KB).
   - Frontend disarankan memakai `GET /ptn/{id}/prodi` untuk tampilan per kampus dan `?nama=` untuk pencarian lintas kampus.
   - Bila traffic/data membesar, pertimbangkan pagination/limit atau endpoint search yang lebih terarah.

2. **Optimasi query pencarian global**
   - `/ptn/{id}/prodi` sudah scoped ke `ptn_id`.
   - `/ptn/prodi` (pencarian global) masih mengambil rujukan terbaru secara global lalu memetakan per prodi; perlu dipersempit dengan join/FTS jika rujukan bertambah banyak.

3. **Kontrak API belum mencakup semua kebutuhan UI**
   - `GET /ptn` hanya `{id, nama}`; belum ada profil kampus (jenis PTN, lokasi, akreditasi, dsb.).
   - Belum ada endpoint detail PTN tunggal.
   - Belum ada auth/API key dan rate limit (memang disengaja: hindari rate limit IP; kontrol abuse disarankan di platform/WAF atau per API key nanti).

4. **Saran belajar**
   - Tampilan/saran sudah tersedia untuk SNBT jika rujukan per-subtes tersedia, tetapi data saat ini belum mendukung. Jangan mengarang nilai subtes.

### D. Operasional dan dokumentasi

1. **Konfigurasi production masih perlu diverifikasi**
   - Panduan deploy kini mengacu ke Railway, tetapi health check, volume SQLite, environment, dan commit yang aktif tetap perlu dicek di dashboard/service production.
   - `render.yaml` masih tersedia sebagai konfigurasi Render alternatif; konfirmasi apakah masih dipakai sebelum menghapusnya.

2. **Monitoring production**
   - Health check tersedia; belum ada dashboard/alert/log monitoring khusus.
   - SQLite satu file; seed dimuat ulang dari `data/seed.json` saat startup. Untuk skala besar, pertimbangkan database server/backup.

3. **Dokumentasi web**
   - Dokumen saat ini berupa Markdown di `docs/`; belum ada situs dokumentasi Astro.
   - Rekomendasi struktur konten Astro: Overview, API Reference, Panduan Frontend, Data & Provenance, Status/Roadmap, Deploy.

## 4. Prinsip yang tidak boleh dilanggar saat lanjut mengembangkan

- Jangan mengarang angka rujukan, passing grade, atau peluang kelulusan.
- Data resmi kampus/SNPMB → `status: "resmi"`; data pihak ketiga → `status: "estimasi"`; selalu sertakan `sumber`, `diakses_pada`, dan `catatan`.
- Jangan menampilkan data estimasi sebagai hasil resmi atau jaminan kelulusan.
- Jangan menambah metrik SNBP yang tidak relevan; SNBP hanya `rata_rata_rapor`.
- SNBT 2026 memakai `literasi_bahasa_indonesia`; mulai 2027 memakai `literasi_ilmu_pengetahuan`.
- Jangan menambah rate limit berbasis IP tanpa keputusan baru; prioritaskan WAF/platform atau API key.
- Endpoint `bandingkan` harus tetap stateless, tidak menyimpan nilai/nilai pribadi, dan tidak memakai AI/LLM.
- Pertahankan SOC: SQL di `db/`, logika di `services/`, route/handler tipis di `routes/`; test route tidak berisi SQL mentah.
- Jaga setiap file di `src/` ≤ 300 baris; setiap perubahan penting disertai dokumen di `docs/`.

## 5. Checklist serah terima

- [x] Endpoint utama dan kontrak JSON berjalan; Swagger UI tersedia.
- [x] 146 PTN, 5.106 prodi, 401 rujukan SNBT, data resmi UI/ITB terisi.
- [x] Provenance wajib dan status `resmi`/`estimasi` sudah dibedakan.
- [x] Cache-Control GET publik + `no-store` health; POST tidak di-cache.
- [x] Search PTN/prodi + FTS5 trigram + fallback query pendek.
- [x] Query rujukan per PTN sudah scoped; test isolasi tersedia.
- [x] 47 test lulus; fmt, clippy, security constraints data tervalidasi.
- [x] Dokumentasi slice 0001-0021 + ringkasan 0022.
- [ ] Push/deploy terbaru ke Railway dan verifikasi live.
- [ ] Benchmark ulang setelah search/scoped query.
- [ ] Verifikasi 4.821 prodi baru ke sumber resmi; lengkapi prodi Universitas Terbuka.
- [ ] Lengkapi data resmi per prodi/rumpun PTN lain.
- [ ] Kumpulkan rujukan per-subtes SNBT (resmi atau estimasi berlabel) dan SNBP jika sumber layak.
- [x] Perbarui panduan deploy agar mengacu ke Railway; status penggunaan `render.yaml` masih perlu dikonfirmasi.
- [ ] Bangun situs dokumentasi Astro bila diperlukan.
