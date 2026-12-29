use std::fs;

use crate::{
    db::validate_seed,
    models::seed::{ProdiDataSeed, ProdiSeed, PtnSeed, SeedData},
};

fn seed_dengan_prodi_data(prodi_data: Vec<ProdiDataSeed>) -> SeedData {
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
        prodi_data,
        rujukan: vec![],
        sumber_belajar: vec![],
    }
}

fn prodi_data(sumber: &str, metrik: &[(&str, f64)]) -> ProdiDataSeed {
    ProdiDataSeed {
        prodi_id: 10,
        jalur: "snbp".into(),
        tahun: 2026,
        status: "resmi".into(),
        sumber: sumber.into(),
        diakses_pada: "2026-12-28".into(),
        catatan: Some("disclaimer".into()),
        metrik: metrik.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

#[test]
fn prodi_data_metrik_dan_sumber_berbeda_boleh() {
    let seed = seed_dengan_prodi_data(vec![
        prodi_data("https://contoh/daya-tampung", &[("daya_tampung", 46.0)]),
        prodi_data(
            "https://contoh/keketatan",
            &[
                ("pendaftar", 1000.0),
                ("diterima", 46.0),
                ("persentase_keketetan", 4.6),
            ],
        ),
    ]);
    validate_seed(&seed).unwrap();
}

#[test]
fn prodi_data_duplikat_dan_metrik_salah_ditolak() {
    let duplikat = seed_dengan_prodi_data(vec![
        prodi_data("https://contoh/a", &[("daya_tampung", 46.0)]),
        prodi_data("https://contoh/a", &[("daya_tampung", 47.0)]),
    ]);
    assert!(
        validate_seed(&duplikat)
            .unwrap_err()
            .to_string()
            .contains("duplikat")
    );

    let pecahan = seed_dengan_prodi_data(vec![prodi_data(
        "https://contoh/a",
        &[("daya_tampung", 46.5)],
    )]);
    assert!(validate_seed(&pecahan).is_err());

    let persen_lebih = seed_dengan_prodi_data(vec![prodi_data(
        "https://contoh/a",
        &[("persentase_keketetan", 100.1)],
    )]);
    assert!(validate_seed(&persen_lebih).is_err());

    let metrik_asing = seed_dengan_prodi_data(vec![prodi_data(
        "https://contoh/a",
        &[("skor_total", 700.0)],
    )]);
    assert!(validate_seed(&metrik_asing).is_err());
}

#[test]
fn prodi_data_mengacu_ke_prodi_tidak_ada_ditolak() {
    let mut data = prodi_data("https://contoh/a", &[("daya_tampung", 46.0)]);
    data.prodi_id = 999;
    let seed = seed_dengan_prodi_data(vec![data]);
    let err = validate_seed(&seed).unwrap_err();
    assert!(err.to_string().contains("prodi_id 999"));
}

#[test]
fn seed_ui_lengkap_dengan_disclaimer() {
    let content = fs::read_to_string("data/seed.json").unwrap();
    let seed: SeedData = serde_json::from_str(&content).unwrap();
    let prodi_ui: Vec<i64> = seed
        .prodi
        .iter()
        .filter(|p| p.ptn_id == 1)
        .map(|p| p.id)
        .collect();
    assert_eq!(prodi_ui.len(), 65);
    assert_eq!(seed.prodi_data.len(), 260);
    for id in prodi_ui {
        let rows: Vec<_> = seed
            .prodi_data
            .iter()
            .filter(|d| d.prodi_id == id)
            .collect();
        assert_eq!(rows.len(), 4);
        assert!(rows.iter().all(|d| {
            d.status == "resmi"
                && d.tahun == 2026
                && d.catatan.as_deref().is_some_and(|c| c.contains("snpmb.id"))
        }));
    }
}
