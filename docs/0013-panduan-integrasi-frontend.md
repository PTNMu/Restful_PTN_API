# 0013 - Panduan Integrasi Frontend

Panduan ini ditujukan untuk frontend yang akan memakai PTN REST API. Isinya mencakup base URL, kontrak endpoint, bentuk response, aturan menampilkan provenance, dan batasan data saat ini.

## Ringkasan

- Base URL lokal: `http://localhost:8080`
- Semua endpoint data berada di bawah prefix `/ptn`
- Swagger UI: `http://localhost:8080/docs`
- OpenAPI JSON: `http://localhost:8080/api-docs/openapi.json`
- Format response: JSON (`application/json`), UTF-8
- Autentikasi: belum ada
- CORS: terbuka untuk semua origin
- Pagination: `GET /ptn/prodi` dan `GET /ptn/{id}/prodi` memakai `page`/`per_page` (default 20, maks 100) dan mengembalikan objek `{ data, pagination }`; `GET /ptn` masih mengembalikan array penuh (146 PTN)
- Rate limit: tidak ada pembatasan berbasis IP di aplikasi; pengguna di jaringan/NAT yang sama tidak saling memblokir.
- Cache: respons `GET` data publik mengirim `Cache-Control: public, max-age=300`; health mengirim `no-store`.

Base URL production: `https://restfulptnapi-production.up.railway.app`. Untuk pengembangan lokal, arahkan konfigurasi frontend ke `http://localhost:8080`, misalnya lewat environment variable `VITE_API_BASE_URL` atau `NEXT_PUBLIC_API_BASE_URL`.

## Daftar endpoint

| Method | Path | Query | Kegunaan |
|---|---|---|---|
| GET | `/` | - | Pesan API + tautan dokumentasi/health/PTN |
| GET | `/ptn/health` | - | Cek status service |
| GET | `/ptn` | `nama` | Daftar/cari PTN |
| GET | `/ptn/prodi` | `nama`, `jenjang`, `jalur`, `page`, `per_page` | Cari prodi lintas PTN (berhalaman) |
| GET | `/ptn/{id}/prodi` | `jenjang`, `jalur`, `page`, `per_page` | Daftar prodi pada satu PTN (berhalaman) |
| GET | `/ptn/{id}/prodi/{prodi_id}` | - | Detail prodi: rumpun, data resmi, rujukan historis |
| GET | `/ptn/{id}/rumpun` | - | Daftar rumpun/fakultas + prodi + data resmi (ITB) |
| POST | `/ptn/{id}/prodi/{prodi_id}/bandingkan` | body JSON | Bandingkan nilai SNBP/SNBT dengan rujukan; saran belajar hanya untuk SNBT |

Keterangan query:

- `nama`: pencarian nama PTN (di `/ptn`) atau nama prodi (di `/ptn/prodi`), case-insensitive, substring. Pencarian memakai index FTS5 trigram untuk query minimal 3 karakter.
- `jenjang`: contoh `S1`, `D4` (tidak case-sensitive).
- `jalur`: hanya `snbp` atau `snbt`. Nilai lain dibalas `400`.
- `page`: nomor halaman mulai dari 1 (default `1`); di bawah 1 dibalas `400`.
- `per_page`: jumlah item per halaman `1..=100` (default `20`); di luar rentang dibalas `400`. Halaman melebihi `total_pages` mengembalikan `200` dengan `data: []`.

### Strategi memuat prodi di frontend

Kedua endpoint daftar prodi kini berhalaman: ambil `data` untuk ditampilkan dan `pagination` untuk tombol halaman berikutnya/terakhir. Kirim `nama`, `jenjang`, dan `jalur` yang sama pada setiap halaman agar hasil dan `total` konsisten.

Alur yang disarankan:

1. Ambil/pilih kampus: `GET /ptn` atau `GET /ptn?nama=...`.
2. Tampilkan prodi kampus terpilih: `GET /ptn/{id}/prodi?jenjang=S1&jalur=snbt&page=1&per_page=20`. Respons hanya berisi prodi milik kampus tersebut.
3. Buka detail hanya saat prodi dipilih: `GET /ptn/{id}/prodi/{prodi_id}`.
4. Panggil `POST /ptn/{id}/prodi/{prodi_id}/bandingkan` untuk perbandingan.
5. Gunakan `GET /ptn/prodi?nama=...&page=...` untuk pencarian lintas kampus dengan kata kunci (minimal 3 karakter memakai index FTS), opsional ditambah `jenjang`/`jalur`.

Rujukan pada setiap halaman diambil hanya untuk `prodi_id` yang ada di halaman tersebut, sehingga tidak memuat rujukan kampus atau prodi lain.

Belum tersedia:

- Endpoint khusus yang menampilkan seluruh `data_resmi` per prodi dalam bentuk list; saat ini data resmi per prodi UI diambil lewat detail prodi.
- Rujukan SNBP belum tersedia; `POST .../bandingkan` untuk SNBP mengembalikan `status_referensi: "belum_tersedia"` tanpa penilaian. Rujukan SNBT 2026 tersedia untuk UNESA (`resmi`) dan UI/ITB/IPB/UB/ITS (`estimasi` pihak ketiga Skuling), hanya metrik `skor_total`.

## Format error

Error dari aplikasi memakai bentuk berikut:

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "resource not found: prodi dengan id 999 pada ptn 1 tidak ditemukan"
  }
}
```

Status yang umum:

- `400 BAD_REQUEST`: parameter tidak valid, misalnya `jalur=mandiri`.
- `404 NOT_FOUND`: PTN/prodi tidak ditemukan, atau `prodi_id` bukan milik `id` PTN tersebut.
- `500 INTERNAL_SERVER_ERROR`: pesan internal disembunyikan menjadi `"Terjadi kesalahan internal"`.

## Kontrak response

### `GET /ptn/health`

```json
{
  "status": "ok",
  "service": "ptn_rest_api",
  "version": "0.1.0"
}
```

### `GET /ptn`

Mengembalikan array `Ptn`:

```json
[
  { "id": 1, "nama": "Universitas Indonesia" },
  { "id": 2, "nama": "Institut Teknologi Bandung" }
]
```

Saat ini ada 146 PTN. Urutan response mengikuti `id` (`ORDER BY id ASC`). Gunakan `?nama=` untuk mencari PTN berdasarkan nama.

### Data item: `Rujukan`

Objek `Rujukan` dipakai untuk `data_resmi` dan `rujukan`:

```json
{
  "jalur": "snbp",
  "tahun": 2026,
  "status": "resmi",
  "sumber": "https://simak.ui.ac.id/daya-tampung-s1-reguler-vokasi-2026",
  "diakses_pada": "2026-12-28",
  "catatan": "Data resmi UI (SIMAK UI). Jika ada perbedaan data SNBP/SNBT, acuan utama adalah snpmb.id. Daya tampung bukan ambang skor kelulusan.",
  "metrik": {
    "daya_tampung": 60
  }
}
```

Field:

- `jalur`: `"snbp"` atau `"snbt"`.
- `tahun`: tahun data, misalnya `2026`.
- `status`: `"resmi"` atau `"estimasi"`.
- `sumber`: URL sumber data; tampilkan sebagai tautan yang bisa dibuka.
- `diakses_pada`: tanggal akses format `YYYY-MM-DD`.
- `catatan`: konteks/disclaimer; bisa `null`.
- `metrik`: map nama metrik ke nilai angka. Angka JSON bisa tampil sebagai `60.0` atau `60`; di JavaScript keduanya `number`.

Penting: satu `data_resmi` bisa berisi beberapa baris untuk `jalur` dan `tahun` yang sama jika sumbernya berbeda. Jangan mengasumsikan hanya ada satu objek per jalur.

### `GET /ptn/prodi` dan `GET /ptn/{id}/prodi`

Mengembalikan objek `ProdiPage` (perhatikan: **bukan array**):

```json
{
  "data": [
    {
      "id": 221,
      "ptn_id": 1,
      "ptn_nama": "Universitas Indonesia",
      "nama": "Akuntansi",
      "jenjang": "S1",
      "rujukan": []
    }
  ],
  "pagination": {
    "page": 1,
    "per_page": 20,
    "total": 5106,
    "total_pages": 256,
    "has_next": true
  }
}
```

Field `pagination`:

- `page` dan `per_page`: halaman aktif dan ukuran halaman yang dipakai.
- `total`: jumlah seluruh prodi yang cocok dengan filter aktif (sebelum `LIMIT/OFFSET`).
- `total_pages`: `0` bila `total = 0`, selain itu `ceil(total / per_page)`.
- `has_next`: `true` bila masih ada halaman berikutnya; pakai ini untuk tombol "Muat lebih lanjut".

Catatan:

- `rujukan` di endpoint list berisi rujukan **tahun terbaru per jalur** untuk prodi pada halaman tersebut; SNBT 2026 tersedia untuk prodi UNESA dan UI/ITB/IPB/UB/ITS, sedangkan SNBP belum tersedia.
- Endpoint list **tidak** mengembalikan `data_resmi`.
- Filter `jalur` hanya memengaruhi pengambilan rujukan, bukan menyembunyikan prodi.
- Untuk UI, daftar prodi berisi 65 prodi S1.
- Urutan stabil: `/ptn/prodi` diurutkan `ptn_nama, nama, id`; `/ptn/{id}/prodi` diurutkan `nama, id`.

### `GET /ptn/{id}/prodi/{prodi_id}`

Mengembalikan `DetailProdi`:

```json
{
  "id": 221,
  "ptn_id": 1,
  "ptn_nama": "Universitas Indonesia",
  "nama": "Akuntansi",
  "jenjang": "S1",
  "rumpun": null,
  "data_resmi": [
    {
      "jalur": "snbp",
      "tahun": 2026,
      "status": "resmi",
      "sumber": "https://simak.ui.ac.id/daya-tampung-s1-reguler-vokasi-2026",
      "diakses_pada": "2026-12-28",
      "catatan": "Data resmi UI (SIMAK UI). Jika ada perbedaan data SNBP/SNBT, acuan utama adalah snpmb.id. Daya tampung bukan ambang skor kelulusan.",
      "metrik": { "daya_tampung": 60 }
    },
    {
      "jalur": "snbp",
      "tahun": 2026,
      "status": "resmi",
      "sumber": "https://simak.ui.ac.id/keketatan-s1-vokasi-ui-2025",
      "diakses_pada": "2026-12-28",
      "catatan": "Data resmi UI (SIMAK UI; URL halaman memuat 2025, tabel berlabel 2026). Jika ada perbedaan data SNBP/SNBT, acuan utama adalah snpmb.id. Persentase keketetan = diterima/pendaftar x 100; bukan ambang skor kelulusan.",
      "metrik": {
        "diterima": 60,
        "pendaftar": 1396,
        "persentase_keketetan": 4.3
      }
    }
  ],
  "rujukan": []
}
```

Field penting:

- `rumpun`: `null` jika prodi tidak dipetakan ke rumpun (misalnya prodi UI); berisi `{ kode, nama }` untuk prodi ITB.
- `data_resmi`: gabungan data resmi rumpun (jika ada) dan data resmi prodi. Untuk UI saat ini berisi 4 baris per prodi: daya tampung SNBP/SNBT dan keketatan SNBP/SNBT.
- `rujukan`: seluruh rujukan historis per prodi; SNBT 2026 tersedia untuk sebagian prodi, SNBP belum tersedia. Tampilkan `status`, `sumber`, `diakses_pada`, dan `catatan`.

Contoh prodi ITB (`GET /ptn/2/prodi/1`): `rumpun` berisi `FITB`, dan `data_resmi` berisi data resmi per rumpun (daya tampung SNBP/SNBT dan tingkat keketetan relatif SNBT).

### `GET /ptn/{id}/rumpun`

Mengembalikan array `RumpunDenganData`:

```json
[
  {
    "id": 15,
    "kode": "AR (SAPPK)",
    "nama": "Program Studi Arsitektur - SAPPK",
    "prodi": [
      { "id": 33, "nama": "Arsitektur", "jenjang": "S1" }
    ],
    "data_resmi": [
      {
        "jalur": "snbp",
        "tahun": 2026,
        "status": "resmi",
        "sumber": "https://admission.itb.ac.id/id/program/sarjana/daya-tampung-dan-keketatan-relatif",
        "diakses_pada": "2026-12-28",
        "catatan": "Daya tampung mahasiswa baru program sarjana ITB tahun akademik 2026/2027.",
        "metrik": { "daya_tampung": 20 }
      }
    ]
  }
]
```

- PTN dengan data rumpun (saat ini ITB): 18 rumpun, total 54 baris `data_resmi`.
- PTN tanpa data rumpun (misalnya UI): response tetap `200` dengan array kosong `[]`.
- PTN yang tidak ada: `404`.

### `POST /ptn/{id}/prodi/{prodi_id}/bandingkan`

Kontrak lengkap ada di `docs/0014-spesifikasi-bandingkan-dan-saran-belajar.md`.

Request SNBP hanya `rata_rata_rapor`; request SNBT memakai map `skor`. Response selalu punya `status_referensi`, `nilai_user`, `referensi`, `posisi`, `selisih`, `fokus`, dan `catatan`.

- SNBP: tidak ada saran belajar; `fokus` selalu `[]` dan `catatan` menjelaskan bahwa SNBP tidak memiliki tes tulis.
- SNBT: `fokus` berisi maksimal 3 subtes dengan selisih negatif terbesar; `sumber_belajar` maksimal 2 link per fokus.
- Jika `rujukan` belum ada: response tetap `200`, `posisi: null`, `fokus: []`, tanpa klaim kurang/lebih.
- `nilai_mapel` tidak didukung dan akan ditolak `400`.

## Arti metrik

Jangan campur metrik data resmi dengan metrik rujukan estimasi.

### Metrik rujukan (`rujukan`)

- Jalur `snbp`: `rata_rata_rapor` (0-100).
- Jalur `snbt`: `skor_total`, `pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_inggris`, `penalaran_matematika` (0-1200), serta:
  - sampai tahun 2026: `literasi_bahasa_indonesia`;
  - mulai tahun 2027: `literasi_ilmu_pengetahuan`.
- Nilai rujukan adalah acuan historis, bukan batas resmi/passing grade.
- Status `resmi` berarti sumber resmi kampus (mis. UNESA) dengan disclaimer; `estimasi` berarti data pihak ketiga (mis. Skuling). SNBP belum tersedia.

### Metrik resmi rumpun (ITB)

- `daya_tampung`: bilangan bulat, jumlah daya tampung.
- `tingkat_keketetan`: bilangan bulat 1-4. Skalanya relatif: `1` cukup ketat sampai `4` sangat ketat. Ini **bukan** persentase.

### Metrik resmi prodi (UI)

- `daya_tampung`: bilangan bulat, daya tampung.
- `pendaftar`: bilangan bulat, jumlah pendaftar.
- `diterima`: bilangan bulat, jumlah diterima menurut halaman resmi UI.
- `persentase_keketetan`: angka 0-100, dihitung dari `diterima / pendaftar x 100`. Semakin kecil nilainya, semakin ketat persaingannya. Ini **bukan** peluang lolos dan **bukan** skala 1-4 ITB.

Nilai `diterima` di halaman keketatan UI bisa berbeda dari `daya_tampung`; keduanya disimpan dari sumber masing-masing dan tidak dikoreksi diam-diam. Ini alasan disclaimer `catatan` wajib ditampilkan.

## Aturan tampilan untuk frontend

1. **Selalu tampilkan provenance** di dekat angka: badge `resmi`/`estimasi`, tautan `sumber`, `diakses_pada`, `tahun`, dan `jalur`.
2. **Tampilkan `catatan`** jika ada, terutama disclaimer UI: acuan SNBP/SNBT adalah `snpmb.id`; data bukan ambang skor kelulusan. Jangan sembunyikan di balik tooltip yang sulit ditemukan.
3. **Tangani data kosong sebagai "belum tersedia"**, bukan angka nol:
   - `rumpun: null` → jangan tampilkan bagian rumpun;
   - `data_resmi: []` → tampilkan empty state;
   - `rujukan: []` → tampilkan "belum ada rujukan per prodi";
   - `/ptn/{id}/rumpun` → `[]` untuk PTN tanpa rumpun.
4. **Grouping**: karena `data_resmi` bisa berisi beberapa baris dengan jalur/tahun sama, kelompokkan berdasarkan `jalur` + `tahun` + `sumber` atau tampilkan sebagai daftar kartu per sumber. Jangan menimpa satu baris dengan baris lain.
5. **Jangan mengarang passing grade atau peluang kelulusan** dari `daya_tampung`, `pendaftar`, `diterima`, atau `persentase_keketetan`. Tampilkan sebagai fakta historis resmi.
6. **Bedakan label** `tingkat_keketetan` ITB (skala 1-4) dan `persentase_keketetan` UI (persen 0-100).
7. **Jangan andalkan urutan array** untuk logika bisnis; urutkan/kelompokkan di frontend sesuai kebutuhan.
8. **Caching**: manfaatkan header `Cache-Control: public, max-age=300` pada endpoint GET data; lakukan caching respons yang jarang berubah (daftar PTN/prodi) untuk mengurangi beban.
9. **Endpoint perbandingan sudah tersedia**, tetapi jangan menampilkan saran belajar untuk SNBP (`fokus` selalu kosong). Untuk SNBT, tampilkan `fokus` + `sumber_belajar` beserta `alasan`/`saran`, dan jangan mengubahnya menjadi klaim peluang kelulusan.

## Alur UI yang disarankan

1. **Beranda / pilih PTN**: `GET /ptn`, tampilkan 5 PTN.
2. **Daftar prodi**: `GET /ptn/{id}/prodi?jenjang=S1&jalur=snbp`.
   - Sediakan filter jenjang dan jalur.
   - Tampilkan `rujukan` jika ada; saat ini biasanya empty state.
3. **Detail prodi**: saat user memilih prodi, panggil `GET /ptn/{id}/prodi/{prodi_id}`.
   - Tampilkan identitas prodi dan rumpun (jika ada).
   - Pisahkan seksi **Data Resmi** (`data_resmi`) dan **Rujukan Historis** (`rujukan`).
   - Di seksi data resmi, tampilkan provenance dan `catatan` untuk setiap baris.
4. **Halaman rumpun (opsional, khusus ITB)**: `GET /ptn/{id}/rumpun` untuk menampilkan fakultas, prodi di dalamnya, dan data resmi rumpun.
5. **Perbandingan nilai**: panggil `POST /ptn/{id}/prodi/{prodi_id}/bandingkan`.
   - SNBP: tampilkan posisi/selisih rata-rata rapor; jangan tampilkan seksi saran belajar.
   - SNBT: tampilkan fokus dan sumber belajar hanya jika `status_referensi == "tersedia"`; jika belum tersedia, tampilkan empty state yang jujur.

## Contoh tipe TypeScript

```ts
export type Jalur = "snbp" | "snbt";
export type StatusData = "resmi" | "estimasi";

export interface Ptn {
  id: number;
  nama: string;
}

export interface Rujukan {
  jalur: Jalur;
  tahun: number;
  status: StatusData;
  sumber: string;
  diakses_pada: string;
  catatan: string | null;
  metrik: Record<string, number>;
}

export interface ProdiDenganRujukan {
  id: number;
  ptn_id: number;
  ptn_nama: string;
  nama: string;
  jenjang: string;
  rujukan: Rujukan[];
}

export interface PaginationMeta {
  page: number;
  per_page: number;
  total: number;
  total_pages: number;
  has_next: boolean;
}

export interface ProdiPage {
  data: ProdiDenganRujukan[];
  pagination: PaginationMeta;
}

export interface DetailProdi {
  id: number;
  ptn_id: number;
  ptn_nama: string;
  nama: string;
  jenjang: string;
  rumpun: { kode: string; nama: string } | null;
  data_resmi: Rujukan[];
  rujukan: Rujukan[];
}

export interface RumpunDenganData {
  id: number;
  kode: string;
  nama: string;
  prodi: { id: number; nama: string; jenjang: string }[];
  data_resmi: Rujukan[];
}

export interface ErrorBody {
  error: { code: string; message: string };
}
```

Contoh helper fetch:

```ts
const BASE_URL = import.meta.env.VITE_API_BASE_URL ?? "http://localhost:8080";

async function apiGet<T>(path: string): Promise<T> {
  const res = await fetch(`${BASE_URL}${path}`);
  if (!res.ok) {
    let message = `Request gagal (${res.status})`;
    try {
      const body = await res.json();
      if (body?.error?.message) message = body.error.message;
    } catch {
      // error non-JSON
    }
    throw new Error(message);
  }
  return res.json() as Promise<T>;
}

// contoh
// const ptn = await apiGet<Ptn[]>("/ptn");
// const halaman = await apiGet<ProdiPage>("/ptn/prodi?page=1&per_page=20");
// const detail = await apiGet<DetailProdi>("/ptn/1/prodi/221");
```

## Cek cepat lokal

```bash
curl http://localhost:8080/ptn/health
curl http://localhost:8080/ptn
curl "http://localhost:8080/ptn/prodi?page=1&per_page=20"
curl "http://localhost:8080/ptn/1/prodi?jenjang=S1&jalur=snbp&page=1&per_page=20"
curl http://localhost:8080/ptn/1/prodi/221
curl http://localhost:8080/ptn/2/prodi/1
curl http://localhost:8080/ptn/2/rumpun
curl -X POST http://localhost:8080/ptn/1/prodi/221/bandingkan \
  -H 'content-type: application/json' \
  -d '{"jalur":"snbp","rata_rata_rapor":82.5}'
curl -X POST http://localhost:8080/ptn/1/prodi/221/bandingkan \
  -H 'content-type: application/json' \
  -d '{"jalur":"snbt","skor":{"skor_total":580,"penalaran_matematika":510}}'
```

Dokumentasi interaktif ada di `/docs`; gunakan Swagger untuk mencoba query dan melihat schema terbaru.
