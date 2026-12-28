use std::collections::{HashMap, HashSet};

use crate::{
    error::AppError,
    models::seed::SeedData,
    services::{
        metrik::{JALUR_VALID, rentang_metrik, rentang_metrik_rumpun},
        provenance::{STATUS_VALID, tanggal_iso_valid},
    },
};

fn validasi_provenance(
    status: &str,
    sumber: &str,
    diakses_pada: &str,
    konteks: &str,
) -> Result<(), AppError> {
    if !STATUS_VALID.contains(&status) {
        return Err(AppError::BadRequest(format!(
            "seed tidak valid: status '{status}' untuk {konteks} tidak dikenal (gunakan: resmi, estimasi)"
        )));
    }
    if sumber.trim().is_empty() {
        return Err(AppError::BadRequest(format!(
            "seed tidak valid: sumber {konteks} kosong"
        )));
    }
    if !tanggal_iso_valid(diakses_pada.trim()) {
        return Err(AppError::BadRequest(format!(
            "seed tidak valid: diakses_pada '{diakses_pada}' untuk {konteks} harus berformat YYYY-MM-DD"
        )));
    }
    Ok(())
}

pub(crate) fn validate_seed(seed: &SeedData) -> Result<(), AppError> {
    let mut ptn_ids = HashSet::new();
    let mut ptn_nama = HashSet::new();
    for ptn in &seed.ptn {
        if !ptn_ids.insert(ptn.id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: ptn id {} muncul lebih dari sekali",
                ptn.id
            )));
        }
        let nama_key = ptn.nama.trim().to_lowercase();
        if nama_key.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: nama ptn id {} kosong",
                ptn.id
            )));
        }
        if !ptn_nama.insert(nama_key.clone()) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: nama ptn '{}' muncul lebih dari sekali",
                ptn.nama
            )));
        }
    }

    let mut prodi_ids = HashSet::new();
    let mut prodi_keys = HashSet::new();
    let mut prodi_ptn = HashMap::new();
    for prodi in &seed.prodi {
        if !prodi_ids.insert(prodi.id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: prodi id {} muncul lebih dari sekali",
                prodi.id
            )));
        }
        if !ptn_ids.contains(&prodi.ptn_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: prodi id {} mengacu ke ptn_id {} yang tidak ada",
                prodi.id, prodi.ptn_id
            )));
        }
        let nama = prodi.nama.trim();
        let jenjang = prodi.jenjang.trim();
        if nama.is_empty() || jenjang.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: prodi id {} memiliki nama/jenjang kosong",
                prodi.id
            )));
        }
        let key = (prodi.ptn_id, nama.to_lowercase(), jenjang.to_lowercase());
        if !prodi_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: prodi '{}' ({}) pada ptn_id {} muncul lebih dari sekali",
                prodi.nama, prodi.jenjang, prodi.ptn_id
            )));
        }
        prodi_ptn.insert(prodi.id, prodi.ptn_id);
    }

    let mut rumpun_ids = HashSet::new();
    let mut rumpun_keys = HashSet::new();
    let mut rumpun_ptn = HashMap::new();
    for rumpun in &seed.rumpun {
        if !rumpun_ids.insert(rumpun.id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: rumpun id {} muncul lebih dari sekali",
                rumpun.id
            )));
        }
        if !ptn_ids.contains(&rumpun.ptn_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: rumpun id {} mengacu ke ptn_id {} yang tidak ada",
                rumpun.id, rumpun.ptn_id
            )));
        }
        let kode = rumpun.kode.trim();
        let nama = rumpun.nama.trim();
        if kode.is_empty() || nama.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: rumpun id {} memiliki kode/nama kosong",
                rumpun.id
            )));
        }
        let key = (rumpun.ptn_id, kode.to_lowercase());
        if !rumpun_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: rumpun kode '{}' pada ptn_id {} muncul lebih dari sekali",
                rumpun.kode, rumpun.ptn_id
            )));
        }
        rumpun_ptn.insert(rumpun.id, rumpun.ptn_id);
    }

    let mut prodi_terpetakan = HashSet::new();
    for mapping in &seed.prodi_rumpun {
        let Some(ptn_prodi) = prodi_ptn.get(&mapping.prodi_id) else {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: pemetaan rumpun mengacu ke prodi_id {} yang tidak ada",
                mapping.prodi_id
            )));
        };
        let Some(ptn_rumpun) = rumpun_ptn.get(&mapping.rumpun_id) else {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: pemetaan prodi_id {} mengacu ke rumpun_id {} yang tidak ada",
                mapping.prodi_id, mapping.rumpun_id
            )));
        };
        if ptn_prodi != ptn_rumpun {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: prodi_id {} dan rumpun_id {} berasal dari PTN berbeda",
                mapping.prodi_id, mapping.rumpun_id
            )));
        }
        if !prodi_terpetakan.insert(mapping.prodi_id) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: prodi_id {} dipetakan ke lebih dari satu rumpun",
                mapping.prodi_id
            )));
        }
    }

    let mut rumpun_data_keys = HashSet::new();
    for data in &seed.rumpun_data {
        if !rumpun_ids.contains(&data.rumpun_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: data rumpun mengacu ke rumpun_id {} yang tidak ada",
                data.rumpun_id
            )));
        }
        if !JALUR_VALID.contains(&data.jalur.as_str()) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: jalur '{}' untuk rumpun_id {} tidak dikenal",
                data.jalur, data.rumpun_id
            )));
        }
        if data.tahun < 2000 {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: tahun data rumpun_id {} tidak valid",
                data.rumpun_id
            )));
        }
        validasi_provenance(
            &data.status,
            &data.sumber,
            &data.diakses_pada,
            &format!("data rumpun_id {}", data.rumpun_id),
        )?;
        if data.metrik.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: metrik data rumpun_id {} jalur {} tahun {} kosong",
                data.rumpun_id, data.jalur, data.tahun
            )));
        }
        for (metrik, nilai) in &data.metrik {
            let Some((min, max)) = rentang_metrik_rumpun(&data.jalur, metrik) else {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik rumpun '{}' tidak dikenal untuk jalur {} (rumpun_id {})",
                    metrik, data.jalur, data.rumpun_id
                )));
            };
            if !nilai.is_finite() || *nilai < min || *nilai > max || nilai.fract() != 0.0 {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik rumpun '{}' rumpun_id {} harus bilangan bulat {}-{}",
                    metrik, data.rumpun_id, min, max
                )));
            }
        }
        let key = (
            data.rumpun_id,
            data.jalur.clone(),
            data.tahun,
            data.sumber.trim().to_string(),
        );
        if !rumpun_data_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: data rumpun_id {} jalur {} tahun {} sumber {} muncul lebih dari sekali",
                data.rumpun_id, data.jalur, data.tahun, data.sumber
            )));
        }
    }

    let mut rujukan_keys = HashSet::new();
    for r in &seed.rujukan {
        if !prodi_ids.contains(&r.prodi_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: rujukan mengacu ke prodi_id {} yang tidak ada",
                r.prodi_id
            )));
        }
        if !JALUR_VALID.contains(&r.jalur.as_str()) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: jalur '{}' untuk prodi_id {} tidak dikenal",
                r.jalur, r.prodi_id
            )));
        }
        if r.tahun < 2000 {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: tahun rujukan prodi_id {} tidak valid",
                r.prodi_id
            )));
        }
        validasi_provenance(
            &r.status,
            &r.sumber,
            &r.diakses_pada,
            &format!("rujukan prodi_id {}", r.prodi_id),
        )?;
        if r.metrik.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: metrik rujukan prodi_id {} jalur {} tahun {} kosong",
                r.prodi_id, r.jalur, r.tahun
            )));
        }
        for (metrik, nilai) in &r.metrik {
            let Some((min, max)) = rentang_metrik(&r.jalur, r.tahun, metrik) else {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik '{}' tidak dikenal untuk jalur {} tahun {} (prodi_id {})",
                    metrik, r.jalur, r.tahun, r.prodi_id
                )));
            };
            if !nilai.is_finite() || *nilai < min || *nilai > max {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik '{}' prodi_id {} harus {}-{}",
                    metrik, r.prodi_id, min, max
                )));
            }
        }
        let key = (r.prodi_id, r.jalur.clone(), r.tahun);
        if !rujukan_keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: rujukan prodi_id {} jalur {} tahun {} muncul lebih dari sekali",
                r.prodi_id, r.jalur, r.tahun
            )));
        }
    }

    Ok(())
}
