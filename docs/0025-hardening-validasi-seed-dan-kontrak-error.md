# 0025 - Hardening Validasi Tanggal, Kontrak Error Query, dan Proteksi Seed

## Konteks / issue terkait

- Issue #22: `tanggal_iso_valid` menerima tanggal kalender mustahil (`2026-02-31`, `2026-04-31`).
- Issue #21: query string invalid mengembalikan `text/plain`, bukan envelope `ErrorBody` JSON.
- Issue #18: key tak dikenal di `seed.json` diabaikan, lalu seluruh data dihapus karena seed kosong dianggap valid.
- Tindak lanjut arsitektur: menolak seed kosong total dan membuat backup database sebelum replace.

## Perubahan yang dilakukan

### 1. Validasi tanggal kalender (#22)

- `src/services/provenance.rs`: `tanggal_iso_valid` kini menghitung batas hari per bulan dan tahun kabisat (`% 4`, `% 100`, `% 400`), tidak lagi sekadar `hari 1..=31`.
- Assertion ditambah untuk `2026-02-31`, `2026-04-31`, `2024-02-29`, `2026-02-29`.
- Jalur validasi seed (`diakses_pada` rujukan dan `terakhir_dicek` sumber belajar) otomatis ikut ketat.

### 2. Kontrak error query konsisten (#21)

- `src/routes/ptn.rs`: `list_ptn`, `cari_prodi`, `list_prodi_by_ptn` memakai `Result<Query<...>, QueryRejection>` dan memetakan rejection ke `AppError::BadRequest(e.body_text())`, mengikuti pola `JsonRejection` di `bandingkan_nilai`.
- Respons error query kini JSON `{"error":{"code":"BAD_REQUEST","message":"..."}}`.

### 3. Parsing seed ketat dan guard seed kosong (#18)

- `src/models/seed.rs`: `#[serde(deny_unknown_fields)]` pada `SeedData` dan seluruh struct seed bersarang. Typo key gagal saat parsing sebelum transaksi.
- `src/db/seed/validate.rs`: `validate_seed` menolak seed yang seluruh koleksinya kosong (`seed kosong: menolak menghapus seluruh data`). Seed parsial tetap diizinkan, sehingga penghapusan entri yang dicabut dari seed tetap bekerja.
- `data/seed.json` diverifikasi tidak memiliki key di luar skema.
- `src/tests/seed_sync.rs` dan `src/tests/seed.rs`: test key tak dikenal (top-level dan nested) serta seed kosong ditolak tanpa menghapus data lama.

### 4. Backup sebelum replace

- `src/db/seed/mod.rs`: setelah validasi dan sebelum transaksi hapus, `backup_sebelum_replace` membuat snapshot DB dengan `VACUUM INTO` ke `<file-db>.backup-<epoch-ms>`. Path di-bind sebagai parameter. Jika backup gagal, seed tidak dimuat dan database tidak dimutasi. Database in-memory dan database yang belum berisi data domain dilewati.
- Setelah transaksi seed berhasil di-commit, backup lama dirotasi: hanya 3 file backup terbaru yang disimpan.
- File backup diabaikan git lewat `.gitignore` (`*.db.backup-*`) dan tidak masuk build context Docker lewat `.dockerignore`.
- Test `backup_dibuat_sebelum_replace_seed` memverifikasi backup berisi data lama, database kosong tidak dibackup, dan rotasi menyisakan 3 backup terbaru.

## Dampak

- Tidak ada perubahan bentuk respons sukses; hanya respons error query yang kini JSON.
- Seed dengan key asing atau kosong total sekarang ditolak; seed parsial tetap bisa menghapus tabel yang tidak disebut (disengaja, sesuai semantik authoritative di `docs/0024`).
- Setiap startup dengan database file yang sudah berisi data akan membuat snapshot sebelum replace; retensi dibatasi 3 backup terbaru dan database kosong tidak dibackup.
- Validasi tanggal lebih ketat: tanggal mustahil di seed kini menggagalkan startup.

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Test terkait: `tanggal_iso_validasi`, `parameter_pagination_tidak_valid_ditolak`, `key_tak_dikenal_menolak_seed_tanpa_menghapus_data`, `seed_tidak_valid_atau_tidak_ada_tidak_menghapus_data`, `backup_dibuat_sebelum_replace_seed`.

## Catatan keamanan/data

- Pertahanan berlapis untuk seed: parsing ketat → validasi sebelum mutasi → guard seed kosong → backup → transaksi atomik.
- Pemulihan manual: hentikan aplikasi, salin file `.backup-<timestamp>` yang diinginkan menimpa file DB, lalu jalankan ulang. Belum ada perintah restore otomatis.
- CI (`cargo test --all-targets`) menjalankan `seed_aktual_valid`, sehingga perubahan `data/seed.json` divalidasi sebelum merge.
- Belum diimplementasikan: guard ambang penurunan persentase data.
