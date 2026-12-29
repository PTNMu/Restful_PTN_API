# 0016 - Hapus Rate Limiting Berbasis IP

## Konteks

Rate limit per IP sebelumnya dipakai untuk mitigasi abuse. Namun pengguna yang berada di satu ruangan/jaringan yang sama (NAT) akan berbagi IP publik, sehingga satu pengguna yang aktif dapat menyebabkan pengguna lain terkena `429 Too Many Requests`. Karena API ini publik, belum punya autentikasi/API key, dan hanya membaca data, rate limit IP di aplikasi bukan pilihan terbaik.

## Perubahan

- Hapus `tower_governor` dan `GovernorLayer` dari router aplikasi.
- Hapus `RATE_LIMIT_PER_SECOND` dan `RATE_LIMIT_BURST` dari `Config`, `.env.example`, dan dokumentasi.
- Perbarui panduan integrasi frontend dan panduan hosting agar tidak lagi menjanjikan respons `429` dari aplikasi.

## Dampak

- API tidak lagi membatasi request berdasarkan IP dan tidak mengembalikan `429` dari aplikasi.
- Kontrak endpoint dan format response lain tidak berubah.
- Pembatasan abuse dapat dilakukan di layer hosting/reverse proxy/WAF jika diperlukan.

## Verifikasi

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## Catatan keamanan/data

- Tidak ada data pribadi yang disimpan; endpoint perbandingan tetap stateless.
- Jika nanti API memiliki autentikasi/API key, rate limit sebaiknya dihitung per key/pengguna, bukan per IP.
