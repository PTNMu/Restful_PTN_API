use std::fs;

use crate::{
    db::{self, load_seed, run_migrations, validate_seed},
    models::seed::{SeedData, SumberBelajarSeed},
};

fn seed_dengan_sumber_belajar(sumber_belajar: Vec<SumberBelajarSeed>) -> SeedData {
    SeedData {
        ptn: vec![],
        prodi: vec![],
        rumpun: vec![],
        prodi_rumpun: vec![],
        rumpun_data: vec![],
        prodi_data: vec![],
        rujukan: vec![],
        sumber_belajar,
    }
}

fn sumber(id: &str) -> SumberBelajarSeed {
    SumberBelajarSeed {
        id: id.into(),
        topik: vec!["penalaran_matematika".into()],
        judul: "Contoh".into(),
        url: "https://contoh.id/materi".into(),
        penyedia: "Penyedia".into(),
        jenis: "modul".into(),
        bahasa: "id".into(),
        gratis: true,
        catatan: None,
        terakhir_dicek: "2026-12-29".into(),
    }
}

#[test]
fn seed_sumber_belajar_aktual_valid_dan_punya_pilot_topik() {
    let content = fs::read_to_string("data/seed.json").unwrap();
    let seed: SeedData = serde_json::from_str(&content).unwrap();
    validate_seed(&seed).unwrap();
    assert_eq!(seed.sumber_belajar.len(), 5);
    for s in &seed.sumber_belajar {
        assert!(s.gratis);
        assert!(s.url.starts_with("https://"));
        assert_eq!(s.terakhir_dicek, "2026-12-29");
    }
    assert!(
        seed.sumber_belajar
            .iter()
            .any(|s| s.topik.contains(&"penalaran_matematika".to_string()))
    );
}

#[test]
fn seed_sumber_belajar_duplikat_dan_data_salah_ditolak() {
    let duplikat = seed_dengan_sumber_belajar(vec![sumber("a"), sumber("a")]);
    assert!(
        validate_seed(&duplikat)
            .unwrap_err()
            .to_string()
            .contains("duplikat")
    );

    let mut url_salah = sumber("a");
    url_salah.url = "ftp://contoh.id/materi".into();
    assert!(validate_seed(&seed_dengan_sumber_belajar(vec![url_salah])).is_err());

    let mut tanggal_salah = sumber("a");
    tanggal_salah.terakhir_dicek = "29-12-2026".into();
    assert!(validate_seed(&seed_dengan_sumber_belajar(vec![tanggal_salah])).is_err());

    let mut topik_salah = sumber("a");
    topik_salah.topik = vec!["Matematika".into()];
    assert!(validate_seed(&seed_dengan_sumber_belajar(vec![topik_salah])).is_err());

    for topik_asing in ["penalaran_matemtika", "literasi", "skor_total"] {
        let mut topik_tidak_dikenal = sumber("a");
        topik_tidak_dikenal.topik = vec![topik_asing.into()];
        let err =
            validate_seed(&seed_dengan_sumber_belajar(vec![topik_tidak_dikenal])).unwrap_err();
        assert!(
            err.to_string().contains("tidak dikenal"),
            "gagal pada {topik_asing}"
        );
    }

    let mut topik_duplikat = sumber("a");
    topik_duplikat.topik = vec!["penalaran_matematika".into(), "penalaran_matematika".into()];
    assert!(validate_seed(&seed_dengan_sumber_belajar(vec![topik_duplikat])).is_err());
}

#[tokio::test]
async fn load_seed_menyimpan_katalog_sumber_belajar() {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    load_seed(&pool, "data/seed.json").await.unwrap();

    let jumlah: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sumber_belajar")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(jumlah, 5);

    let topik: Vec<String> = sqlx::query_scalar(
        "SELECT topik FROM sumber_belajar_topik
         WHERE sumber_id = 'kelasgratis-penalaran-matematika'
         ORDER BY topik ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(topik, vec!["penalaran_matematika"]);
}
