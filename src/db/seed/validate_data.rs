use std::collections::HashSet;

use crate::{
    error::AppError,
    models::seed::{ProdiDataSeed, RumpunDataSeed},
    services::metrik::{JALUR_VALID, rentang_metrik_prodi, rentang_metrik_rumpun},
};

use super::validate::validasi_provenance;

pub(super) fn validasi_rumpun_data(
    data_rows: &[RumpunDataSeed],
    rumpun_ids: &HashSet<i64>,
) -> Result<(), AppError> {
    let mut keys = HashSet::new();
    for data in data_rows {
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
        if !keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: data rumpun_id {} jalur {} tahun {} sumber {} muncul lebih dari sekali",
                data.rumpun_id, data.jalur, data.tahun, data.sumber
            )));
        }
    }
    Ok(())
}

pub(super) fn validasi_prodi_data(
    data_rows: &[ProdiDataSeed],
    prodi_ids: &HashSet<i64>,
) -> Result<(), AppError> {
    let mut keys = HashSet::new();
    for data in data_rows {
        if !prodi_ids.contains(&data.prodi_id) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: data prodi mengacu ke prodi_id {} yang tidak ada",
                data.prodi_id
            )));
        }
        if !JALUR_VALID.contains(&data.jalur.as_str()) {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: jalur '{}' untuk prodi_id {} tidak dikenal",
                data.jalur, data.prodi_id
            )));
        }
        if data.tahun < 2000 {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: tahun data prodi_id {} tidak valid",
                data.prodi_id
            )));
        }
        validasi_provenance(
            &data.status,
            &data.sumber,
            &data.diakses_pada,
            &format!("data prodi_id {}", data.prodi_id),
        )?;
        if data.metrik.is_empty() {
            return Err(AppError::BadRequest(format!(
                "seed tidak valid: metrik data prodi_id {} jalur {} tahun {} kosong",
                data.prodi_id, data.jalur, data.tahun
            )));
        }
        for (metrik, nilai) in &data.metrik {
            let Some((min, max)) = rentang_metrik_prodi(&data.jalur, metrik) else {
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik prodi '{}' tidak dikenal untuk jalur {} (prodi_id {})",
                    metrik, data.jalur, data.prodi_id
                )));
            };
            let boleh_pecahan = metrik == "persentase_keketetan";
            let tidak_valid = !nilai.is_finite()
                || *nilai < min
                || *nilai > max
                || (!boleh_pecahan && nilai.fract() != 0.0);
            if tidak_valid {
                let jenis = if boleh_pecahan {
                    "berada"
                } else {
                    "berupa bilangan bulat"
                };
                return Err(AppError::BadRequest(format!(
                    "seed tidak valid: metrik prodi '{}' prodi_id {} harus {jenis} pada rentang {}-{}",
                    metrik, data.prodi_id, min, max
                )));
            }
        }
        let key = (
            data.prodi_id,
            data.jalur.clone(),
            data.tahun,
            data.sumber.trim().to_string(),
        );
        if !keys.insert(key) {
            return Err(AppError::Conflict(format!(
                "seed duplikat: data prodi_id {} jalur {} tahun {} sumber {} muncul lebih dari sekali",
                data.prodi_id, data.jalur, data.tahun, data.sumber
            )));
        }
    }
    Ok(())
}
