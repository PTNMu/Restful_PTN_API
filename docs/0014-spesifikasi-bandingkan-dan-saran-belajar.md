# 0014 - Perbandingan Nilai dan Saran Belajar

Status: **sudah diimplementasikan** untuk v0.

## Tujuan

- Membandingkan nilai SNBP atau SNBT user dengan `rujukan` prodi/jalur yang tersedia.
- Untuk SNBT, jika nilai user di bawah referensi, memberi fokus belajar yang konkret dan link sumber belajar terkurasi.
- SNBP tidak memiliki tes tulis, sehingga **tidak diberi saran belajar**; endpoint hanya membandingkan rata-rata rapor dengan rujukan.
- Tetap jujur: jika referensi belum ada, jangan menyatakan nilai user kurang/lebih dan jangan mengarang peluang kelulusan.
- Tidak menyimpan data pribadi/nilai user.

## Endpoint

```text
POST /ptn/{id}/prodi/{prodi_id}/bandingkan
```

Path `prodi_id` harus milik PTN `id`; jika tidak cocok → `404`.

### Request SNBP

```json
{
  "jalur": "snbp",
  "rata_rata_rapor": 82.5
}
```

- `rata_rata_rapor`: wajib, 0-100.
- `nilai_mapel` tidak didukung; field asing ditolak `400`.
- Response SNBP selalu `fokus: []`; tidak ada saran belajar atau link sumber belajar.

### Request SNBT

```json
{
  "jalur": "snbt",
  "skor": {
    "skor_total": 580,
    "penalaran_matematika": 510,
    "literasi_bahasa_inggris": 560
  }
}
```

- `skor`: map metrik ke nilai 0-1200; minimal satu metrik diisi.
- Metrik yang diterima: `pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_inggris`, `penalaran_matematika`, `skor_total`, serta `literasi_bahasa_indonesia` (2026) atau `literasi_ilmu_pengetahuan` (2027). Karena request tidak membawa tahun, kedua nama literasi diterima; perbandingan hanya dilakukan untuk nama metrik yang sama dengan referensi.
- `posisi` dan `selisih` mengikuti `skor_total` jika diinput dan tersedia di referensi. Jika tidak, keduanya `null`, tetapi subtes tetap bisa dibandingkan untuk `fokus`.
- `skor_total` tidak dijadikan item `fokus` karena bukan subtes yang bisa dilatih langsung.

### Aturan validasi

- `jalur` hanya `snbp` atau `snbt`.
- Nilai di luar rentang, field asing/tidak dikenal, atau JSON tidak valid → `400 BAD_REQUEST`.
- Request diproses stateless; nilai user tidak disimpan ke database.

## Response

### SNBP dengan referensi tersedia

```json
{
  "ptn_id": 1,
  "prodi_id": 221,
  "jalur": "snbp",
  "status_referensi": "tersedia",
  "nilai_user": {
    "rata_rata_rapor": 82.5
  },
  "referensi": {
    "tahun": 2026,
    "status": "resmi",
    "sumber": "https://contoh.invalid/sumber-rujukan",
    "diakses_pada": "2026-12-29",
    "catatan": "Rujukan historis, bukan passing grade resmi.",
    "metrik": { "rata_rata_rapor": 86 }
  },
  "posisi": "di_bawah",
  "selisih": -3.5,
  "fokus": [],
  "catatan": "Jalur SNBP tidak memiliki tes tulis; endpoint ini hanya membandingkan rata-rata rapor dengan rujukan. Saran belajar tersedia untuk jalur SNBT."
}
```

### SNBT dengan referensi tersedia

```json
{
  "ptn_id": 1,
  "prodi_id": 221,
  "jalur": "snbt",
  "status_referensi": "tersedia",
  "nilai_user": {
    "skor": {
      "skor_total": 580,
      "penalaran_matematika": 510,
      "literasi_bahasa_inggris": 560
    }
  },
  "referensi": {
    "tahun": 2026,
    "status": "resmi",
    "sumber": "https://contoh.invalid/sumber-rujukan",
    "diakses_pada": "2026-12-29",
    "catatan": "Rujukan historis, bukan passing grade resmi.",
    "metrik": {
      "skor_total": 700,
      "penalaran_matematika": 600,
      "literasi_bahasa_inggris": 650
    }
  },
  "posisi": "di_bawah",
  "selisih": -120,
  "fokus": [
    {
      "kode": "penalaran_matematika",
      "topik": "Penalaran Matematika",
      "nilai_user": 510,
      "nilai_referensi": 600,
      "selisih": -90,
      "alasan": "Skor Penalaran Matematika 90 poin di bawah referensi.",
      "saran": "Fokus memperkuat Penalaran Matematika; kejar selisih 90 poin dari referensi.",
      "sumber_belajar": [
        {
          "id": "kelasgratis-penalaran-matematika",
          "judul": "Materi Penalaran Matematika UTBK-SNBT",
          "url": "https://kelasgratis.com/utbk/penalaran-matematika",
          "penyedia": "KelasGratis",
          "jenis": "modul",
          "terakhir_dicek": "2026-12-29"
        }
      ]
    }
  ],
  "catatan": "Saran belajar adalah panduan tambahan, bukan jaminan kelulusan."
}
```

### Referensi belum tersedia

Seluruh prodi saat ini belum memiliki `rujukan`, sehingga response yang diharapkan untuk sementara adalah:

```json
{
  "ptn_id": 1,
  "prodi_id": 221,
  "jalur": "snbp",
  "status_referensi": "belum_tersedia",
  "nilai_user": {
    "rata_rata_rapor": 82.5
  },
  "referensi": null,
  "posisi": null,
  "selisih": null,
  "fokus": [],
  "catatan": "Data rujukan nilai untuk prodi/jalur ini belum tersedia; sistem tidak menilai kurang atau lebih."
}
```

Response valid tanpa referensi tetap `200 OK`; bukan `404`, karena prodi ada dan request valid, hanya data pembandingnya belum tersedia.

### Definisi field

- `status_referensi`: `"tersedia"` atau `"belum_tersedia"`.
- `referensi`: rujukan terbaru untuk kombinasi prodi + jalur (tahun terbesar). Bukan `data_resmi` (daya tampung/keketetan bukan ambang nilai).
- `posisi`: `"di_atas"`, `"setara"`, `"di_bawah"`, atau `null`; dihitung dari metrik utama (`rata_rata_rapor` untuk SNBP, `skor_total` untuk SNBT).
- `selisih`: `nilai_user - nilai_referensi` untuk metrik utama; `null` jika tidak dapat dihitung.
- `fokus`: hanya untuk SNBT; maksimal 3 item, hanya diisi jika referensi tersedia dan metrik user di bawah referensi.
- `sumber_belajar`: maksimal 2 link per fokus, berasal dari katalog terkurasi; tidak pernah di-generate otomatis.
- `catatan`: konteks/disclaimer; untuk SNBP menjelaskan bahwa tidak ada saran belajar.

## Aturan pemilihan fokus

### SNBP

- Tidak ada pemilihan fokus atau sumber belajar.
- Hanya membandingkan `rata_rata_rapor` dengan referensi dan mengembalikan `posisi`, `selisih`, serta provenance referensi.

### SNBT

1. Bandingkan setiap metrik subtes yang diinput (kecuali `skor_total`) dengan metrik yang sama pada referensi.
2. Ambil metrik yang selisihnya negatif, urut dari selisih terbesar (paling tertinggal), maksimal 3.
3. Metrik yang tidak ada di referensi tidak dibandingkan.
4. Jika tidak ada metrik yang di bawah referensi → `fokus: []`.

## Katalog `sumber_belajar`

Katalog disimpan sebagai data terkurasi manual, bukan hasil AI, dimuat lewat `data/seed.json`.

### Skema seed

```json
{
  "sumber_belajar": [
    {
      "id": "kelasgratis-tps",
      "topik": ["pu", "ppu", "pbm", "pk"],
      "judul": "Materi TPS UTBK-SNBT",
      "url": "https://kelasgratis.com/utbk/tps",
      "penyedia": "KelasGratis",
      "jenis": "modul",
      "bahasa": "id",
      "gratis": true,
      "catatan": "Materi latihan TPS per subtes; situs independen, bukan soal resmi SNPMB.",
      "terakhir_dicek": "2026-12-29"
    }
  ]
}
```

### Isi katalog saat ini

| ID | Topik | URL |
|---|---|---|
| `kelasgratis-tps` | `pu`, `ppu`, `pbm`, `pk` | https://kelasgratis.com/utbk/tps |
| `kelasgratis-literasi` | `literasi_bahasa_indonesia`, `literasi_bahasa_inggris` | https://kelasgratis.com/utbk/literasi |
| `kelasgratis-penalaran-matematika` | `penalaran_matematika` | https://kelasgratis.com/utbk/penalaran-matematika |
| `khan-academy-matematika` | `penalaran_matematika`, `pk` | https://id.khanacademy.org/math |
| `rumah-pendidikan-ruang-murid` | `literasi_bahasa_indonesia`, `literasi_bahasa_inggris` | https://rumah.pendidikan.go.id/ruang/murid |

Catatan katalog:

- KelasGratis adalah situs independen, bukan afiliasi SNPMB; materinya dipetakan ke subtes UTBK-SNBT dan bukan soal resmi.
- Khan Academy dipakai untuk fondasi matematika/kuantitatif, bukan format soal UTBK.
- Ruang Murid adalah sumber resmi Kemendikdasmen; fitur lengkap membutuhkan akun `belajar.id` dan bukan materi khusus UTBK.
- `terakhir_dicek` katalog saat ini `2026-12-29`; link perlu dicek ulang berkala (target operasional minimal 2 kali setahun).
- `literasi_ilmu_pengetahuan` (2027) belum punya sumber terkurasi; response fokus akan berisi `sumber_belajar: []` sampai katalog ditambah.
- Materi tidak disalin/di-embed; API hanya mengarahkan ke sumber asli.

### Aturan validasi katalog

- `id`: unik dan tidak kosong.
- `topik`: daftar slug lowercase unik; harus cocok dengan kode metrik SNBT di service.
- `url`: wajib `http` atau `https`; tanpa spasi; dapat dibuka publik; bukan link afiliasi.
- `judul`, `penyedia`, `jenis`, `bahasa`: wajib diisi.
- `gratis`: boolean; prioritaskan sumber gratis.
- `terakhir_dicek`: format `YYYY-MM-DD`.
- Jika tidak ada sumber belajar yang cocok untuk sebuah fokus, `sumber_belajar: []` dan `catatan` menyebut sumber belum tersedia.

## Di luar cakupan v0

- Menyimpan riwayat nilai/user profile.
- Saran belajar untuk SNBP.
- Generate saran dengan AI/LLM.
- Rekomendasi prodi alternatif.
- Scraping atau menyalin konten penyedia belajar.
- CMS/admin untuk mengelola katalog.

## Implementasi

- Tabel: `sumber_belajar`, `sumber_belajar_topik`.
- Service: `src/services/bandingkan.rs` (orchestration + validasi) dan `src/services/saran.rs` (pemilihan fokus SNBT).
- Route: `POST /ptn/{id}/prodi/{prodi_id}/bandingkan` di `src/routes/ptn.rs`, terdaftar di OpenAPI.
- Test: `src/tests/bandingkan.rs` dan `src/tests/seed_sumber_belajar.rs`.
- Panduan frontend: lihat `docs/0013-panduan-integrasi-frontend.md`.
