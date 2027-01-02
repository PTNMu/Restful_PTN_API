use std::fs;

use crate::{
    db::{self, DbPool, load_seed, run_migrations, validate_seed},
    models::seed::{
        ProdiRumpunSeed, ProdiSeed, PtnSeed, RujukanSeed, RumpunDataSeed, RumpunSeed, SeedData,
    },
};

async fn setup_pool() -> DbPool {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    run_migrations(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn migrations_work_and_empty_seed_rejected() {
    let pool = setup_pool().await;
    let seed = SeedData {
        ptn: vec![],
        prodi: vec![],
        rumpun: vec![],
        prodi_rumpun: vec![],
        rumpun_data: vec![],
        prodi_data: vec![],
        rujukan: vec![],
        sumber_belajar: vec![],
    };
    assert!(validate_seed(&seed).is_err());
    load_seed(&pool, "data/does-not-exist.json").await.unwrap();
}

#[tokio::test]
async fn duplicate_ptn_id_rejected() {
    let seed = SeedData {
        ptn: vec![
            PtnSeed {
                id: 1,
                nama: "A".into(),
            },
            PtnSeed {
                id: 1,
                nama: "B".into(),
            },
        ],
        prodi: vec![],
        rumpun: vec![],
        prodi_rumpun: vec![],
        rumpun_data: vec![],
        prodi_data: vec![],
        rujukan: vec![],
        sumber_belajar: vec![],
    };
    let err = validate_seed(&seed).unwrap_err();
    assert!(err.to_string().contains("duplikat"));
}

fn seed_dengan_rujukan(rujukan: Vec<RujukanSeed>) -> SeedData {
    SeedData {
        ptn: vec![PtnSeed {
            id: 1,
            nama: "PTN A".into(),
        }],
        prodi: vec![ProdiSeed {
            id: 10,
            ptn_id: 1,
            nama: "Informatika".into(),
            jenjang: "S1".into(),
        }],
        rumpun: vec![],
        prodi_rumpun: vec![],
        rumpun_data: vec![],
        prodi_data: vec![],
        rujukan,
        sumber_belajar: vec![],
    }
}

fn rujukan(jalur: &str, tahun: i64, metrik: &[(&str, f64)]) -> RujukanSeed {
    RujukanSeed {
        prodi_id: 10,
        jalur: jalur.into(),
        tahun,
        status: "resmi".into(),
        sumber: "s1".into(),
        diakses_pada: "2026-01-01".into(),
        catatan: None,
        metrik: metrik.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

fn seed_dengan_rumpun(rumpun_data: Vec<RumpunDataSeed>) -> SeedData {
    SeedData {
        ptn: vec![PtnSeed {
            id: 1,
            nama: "PTN A".into(),
        }],
        prodi: vec![ProdiSeed {
            id: 10,
            ptn_id: 1,
            nama: "Informatika".into(),
            jenjang: "S1".into(),
        }],
        rumpun: vec![RumpunSeed {
            id: 100,
            ptn_id: 1,
            kode: "FMIPA-M".into(),
            nama: "FMIPA Matematika".into(),
        }],
        prodi_rumpun: vec![ProdiRumpunSeed {
            prodi_id: 10,
            rumpun_id: 100,
        }],
        rumpun_data,
        prodi_data: vec![],
        rujukan: vec![],
        sumber_belajar: vec![],
    }
}

fn rumpun_data(metrik: &[(&str, f64)]) -> RumpunDataSeed {
    RumpunDataSeed {
        rumpun_id: 100,
        jalur: "snbt".into(),
        tahun: 2026,
        status: "resmi".into(),
        sumber: "https://contoh/resmi".into(),
        diakses_pada: "2026-12-28".into(),
        catatan: None,
        metrik: metrik.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

#[tokio::test]
async fn duplicate_rujukan_per_prodi_jalur_tahun_rejected() {
    let seed = seed_dengan_rujukan(vec![
        rujukan("snbp", 2025, &[("rata_rata_rapor", 80.0)]),
        rujukan("snbp", 2025, &[("rata_rata_rapor", 82.0)]),
    ]);
    let err = validate_seed(&seed).unwrap_err();
    assert!(err.to_string().contains("duplikat"));
}

#[tokio::test]
async fn jalur_sama_beda_tahun_atau_jalur_boleh() {
    let seed = seed_dengan_rujukan(vec![
        rujukan("snbp", 2025, &[("rata_rata_rapor", 80.0)]),
        rujukan("snbp", 2026, &[("rata_rata_rapor", 82.0)]),
        rujukan("snbt", 2026, &[("skor_total", 700.0)]),
    ]);
    validate_seed(&seed).unwrap();
}

#[tokio::test]
async fn metrik_harus_sesuai_jalur_dan_tahun() {
    let salah_tahun = seed_dengan_rujukan(vec![rujukan(
        "snbt",
        2027,
        &[("literasi_bahasa_indonesia", 600.0)],
    )]);
    assert!(validate_seed(&salah_tahun).is_err());

    let baru = seed_dengan_rujukan(vec![rujukan(
        "snbt",
        2027,
        &[("literasi_ilmu_pengetahuan", 600.0)],
    )]);
    validate_seed(&baru).unwrap();

    let salah_jalur = seed_dengan_rujukan(vec![rujukan("snbp", 2026, &[("skor_total", 700.0)])]);
    assert!(validate_seed(&salah_jalur).is_err());

    let jalur_asing = seed_dengan_rujukan(vec![rujukan("mandiri", 2026, &[("skor_total", 70.0)])]);
    assert!(validate_seed(&jalur_asing).is_err());
}

#[tokio::test]
async fn nilai_metrik_di_luar_rentang_ditolak() {
    let rapor_lebih =
        seed_dengan_rujukan(vec![rujukan("snbp", 2026, &[("rata_rata_rapor", 101.0)])]);
    assert!(validate_seed(&rapor_lebih).is_err());

    let utbk_negatif = seed_dengan_rujukan(vec![rujukan("snbt", 2026, &[("skor_total", -1.0)])]);
    assert!(validate_seed(&utbk_negatif).is_err());
}

#[tokio::test]
async fn provenance_rujukan_wajib() {
    let mut status_salah = rujukan("snbp", 2026, &[("rata_rata_rapor", 85.0)]);
    status_salah.status = "asal".into();
    assert!(
        validate_seed(&seed_dengan_rujukan(vec![status_salah]))
            .unwrap_err()
            .to_string()
            .contains("status")
    );

    let mut tanggal_salah = rujukan("snbp", 2026, &[("rata_rata_rapor", 85.0)]);
    tanggal_salah.diakses_pada = "28-12-2026".into();
    assert!(validate_seed(&seed_dengan_rujukan(vec![tanggal_salah])).is_err());

    let mut sumber_kosong = rujukan("snbp", 2026, &[("rata_rata_rapor", 85.0)]);
    sumber_kosong.sumber = "  ".into();
    assert!(validate_seed(&seed_dengan_rujukan(vec![sumber_kosong])).is_err());

    let mut estimasi_tanpa_catatan = rujukan("snbp", 2026, &[("rata_rata_rapor", 85.0)]);
    estimasi_tanpa_catatan.status = "estimasi".into();
    assert!(
        validate_seed(&seed_dengan_rujukan(vec![estimasi_tanpa_catatan.clone()]))
            .unwrap_err()
            .to_string()
            .contains("catatan")
    );

    estimasi_tanpa_catatan.catatan = Some("  ".into());
    assert!(validate_seed(&seed_dengan_rujukan(vec![estimasi_tanpa_catatan])).is_err());

    let mut estimasi_bercatatan = rujukan("snbp", 2026, &[("rata_rata_rapor", 85.0)]);
    estimasi_bercatatan.status = "estimasi".into();
    estimasi_bercatatan.catatan = Some("Estimasi pihak ketiga Skuling".into());
    validate_seed(&seed_dengan_rujukan(vec![estimasi_bercatatan])).unwrap();
}

#[tokio::test]
async fn metrik_rumpun_validasi() {
    assert!(
        validate_seed(&seed_dengan_rumpun(vec![rumpun_data(&[(
            "daya_tampung",
            46.0
        )])]))
        .is_ok()
    );
    assert!(
        validate_seed(&seed_dengan_rumpun(vec![rumpun_data(&[(
            "daya_tampung",
            46.5
        )])]))
        .is_err()
    );
    assert!(
        validate_seed(&seed_dengan_rumpun(vec![rumpun_data(&[(
            "tingkat_keketetan",
            5.0
        )])]))
        .is_err()
    );
    assert!(
        validate_seed(&seed_dengan_rumpun(vec![rumpun_data(&[(
            "skor_total",
            700.0
        )])]))
        .is_err()
    );
}

#[tokio::test]
async fn prodi_rumpun_beda_ptn_ditolak() {
    let mut seed = seed_dengan_rumpun(vec![]);
    seed.ptn.push(PtnSeed {
        id: 2,
        nama: "PTN B".into(),
    });
    seed.rumpun[0].ptn_id = 2;
    let err = validate_seed(&seed).unwrap_err();
    assert!(err.to_string().contains("PTN berbeda"));
}

#[tokio::test]
async fn rumpun_data_duplikat_ditolak() {
    let seed = seed_dengan_rumpun(vec![
        rumpun_data(&[("daya_tampung", 46.0)]),
        rumpun_data(&[("daya_tampung", 47.0)]),
    ]);
    let err = validate_seed(&seed).unwrap_err();
    assert!(err.to_string().contains("duplikat"));
}

#[test]
fn seed_aktual_valid() {
    let content = fs::read_to_string("data/seed.json").unwrap();
    let seed: SeedData = serde_json::from_str(&content).unwrap();
    validate_seed(&seed).unwrap();
}

#[tokio::test]
async fn db_unique_constraint_rejects_duplicate() {
    let pool = setup_pool().await;
    sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A')")
        .execute(&pool)
        .await
        .unwrap();
    let res = sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN B')")
        .execute(&pool)
        .await;
    assert!(res.is_err());
}
