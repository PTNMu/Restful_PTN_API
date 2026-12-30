# 0017 - Cache-Control dan Benchmark Awal

## Konteks

Setelah rate limiting berbasis IP dihapus (lihat 0016), beban endpoint publik perlu dikelola tanpa memblokir pengguna yang berbagi IP/NAT. Saat dokumen ini dibuat (sebelum 0018), audit singkat data `data/seed.json` menunjukkan `rujukan` masih kosong (`0` entri); data resmi per prodi SNBP/SNBT belum tersedia untuk diisi tanpa mengarang angka. Sementara menunggu sumber data rujukan, dikerjakan perbaikan yang tidak bergantung data: caching header untuk endpoint GET publik dan benchmark awal.

## Perubahan

- Tambah middleware `cache_headers` di `src/app.rs`:
  - `GET /`, `/ptn`, dan `/ptn/...` yang sukses mendapat `Cache-Control: public, max-age=300`.
  - `GET /ptn/health` mendapat `Cache-Control: no-store`.
  - Endpoint non-GET seperti `POST .../bandingkan` tidak diberi cache publik.
- Tambah test `src/tests/cache.rs` untuk header GET data dan health.
- Tambah skrip benchmark k6 `bench/k6-ptn.js` untuk endpoint health, daftar PTN, daftar prodi, detail prodi, dan `bandingkan` (SNBP). Skrip diperbarui setelah data nasional masuk untuk mencakup pencarian prodi, daftar prodi UI dan UNESA, detail prodi UNESA, serta `bandingkan` SNBP dan SNBT; `VUS`, `DURATION`, dan `SLEEP_SECONDS` dapat diatur lewat environment.

## Dampak

- Tidak ada perubahan path, bentuk JSON, atau kontrak API.
- Browser, frontend, atau proxy dapat melakukan cache respons GET publik selama 5 menit.
- Respons error dan endpoint perbandingan tidak di-cache.
- Endpoint GET publik lebih ramah untuk dipakai bersama di satu jaringan tanpa rate limit IP.

## Benchmark lokal

Dijalankan dengan binary release lokal (`target/release/ptn_rest_api`), database SQLite sementara, 10 thread × 300 request campuran ke `/ptn`, `/ptn/1/prodi`, dan `/ptn/1/prodi/221`:

| Metrik | Hasil |
|---|---|
| Total request | 3000 |
| Error | 0 |
| Throughput | ~3306 req/detik |
| p50 | 2,51 ms |
| p95 | 4,89 ms |
| p99 | 7,89 ms |
| mean | 2,78 ms |

Catatan: ini baseline lokal (localhost, release build, tanpa network latency, tanpa cold start Railway). Bukan jaminan performa produksi.

Cara menjalankan benchmark k6:

```bash
BASE_URL=http://127.0.0.1:8080 k6 run bench/k6-ptn.js
```

## Benchmark ulang dengan data nasional

Dijalankan 2026-12-30 dengan binary release lokal, database SQLite sementara hasil seed `data/seed.json` (146 PTN, 5.106 prodi, 401 rujukan), k6 v2.4.0, 10 VUs selama 30 detik, `SLEEP_SECONDS=0.2`, ke endpoint health, `/ptn`, `/ptn/prodi?nama=kedokteran`, `/ptn/1/prodi`, `/ptn/115/prodi`, `/ptn/115/prodi/2476`, serta `bandingkan` SNBP dan SNBT:

| Metrik | Hasil |
|---|---|
| Iterasi | 720 |
| Total request | 5760 |
| Throughput | 190,40 req/detik |
| Check berhasil | 5760 / 5760 (100%) |
| Error HTTP | 0 |
| mean | 27,28 ms |
| median | 7,33 ms |
| p90 | 97,21 ms |
| p95 | 106,45 ms |
| max | 120,11 ms |
| Threshold | lulus (`http_req_failed<1%`, `p(95)<500ms`) |

Catatan: angka throughput tidak sebanding langsung dengan baseline sebelumnya karena skrip, jumlah endpoint per iterasi, jeda, dan ukuran data berbeda. Ini tetap benchmark lokal tanpa network latency atau cold start Railway.

## Verifikasi

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test` (43 passed)
- `BASE_URL=http://127.0.0.1:18080 k6 run bench/k6-ptn.js` → 5760 check lulus, 0 error, p95 106,45 ms
- Cek header lokal: `curl -i http://127.0.0.1:8080/ptn` → ada `cache-control: public, max-age=300`
- Cek health: `curl -i http://127.0.0.1:8080/ptn/health` → ada `cache-control: no-store`

## Catatan keamanan/data

- Hanya respons GET sukses yang di-cache; data user dari `POST .../bandingkan` tidak pernah disimpan atau di-cache.
- Cache bukan pengganti kontrol abuse; jika nanti diperlukan, gunakan kontrol di platform hosting/WAF atau API key per consumer.
