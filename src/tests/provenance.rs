use std::fs;

use crate::{db::validate_seed, models::seed::SeedData};

#[test]
fn rujukan_unesa_resmi_dan_skuling_estimasi_dengan_keterangan() {
    let content = fs::read_to_string("data/seed.json").unwrap();
    let seed: SeedData = serde_json::from_str(&content).unwrap();
    validate_seed(&seed).unwrap();

    let unesa = seed
        .rujukan
        .iter()
        .find(|r| r.sumber.contains("unesa.ac.id"))
        .unwrap();
    assert_eq!(unesa.status, "resmi");
    assert!(
        unesa
            .catatan
            .as_deref()
            .unwrap()
            .contains("Data resmi kampus UNESA")
    );

    let skuling = seed
        .rujukan
        .iter()
        .filter(|r| r.sumber.contains("skuling.id"))
        .collect::<Vec<_>>();
    assert!(!skuling.is_empty());
    assert!(skuling.iter().all(|r| r.status == "estimasi"));
    for r in skuling {
        let catatan = r.catatan.as_deref().unwrap();
        assert!(catatan.contains("pihak ketiga") && catatan.contains("bukan data resmi"));
    }
}
