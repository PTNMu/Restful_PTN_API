use std::collections::{BTreeMap, HashMap};

use crate::{
    db::{
        self, DbPool,
        ptn::{MetrikRow, ProdiRow, RujukanRow},
    },
    error::AppError,
    models::{
        prodi::{ProdiDenganRujukan, Rujukan},
        ptn::Ptn,
    },
    services::metrik::JALUR_VALID,
};

pub async fn list_ptn(db: &DbPool) -> Result<Vec<Ptn>, AppError> {
    db::ptn::list_ptn(db).await
}

pub async fn cari_prodi(
    db: &DbPool,
    nama: Option<&str>,
    jenjang: Option<&str>,
    jalur: Option<&str>,
) -> Result<Vec<ProdiDenganRujukan>, AppError> {
    validasi_jalur(jalur)?;

    let nama = nama.unwrap_or_default().trim();
    let jenjang = jenjang.unwrap_or_default().trim();
    let prodi_rows = db::ptn::cari_prodi(db, nama, jenjang).await?;
    lengkapi_rujukan(db, prodi_rows, jalur).await
}

pub async fn list_prodi_by_ptn(
    db: &DbPool,
    ptn_id: i64,
    jenjang: Option<&str>,
    jalur: Option<&str>,
) -> Result<Vec<ProdiDenganRujukan>, AppError> {
    validasi_jalur(jalur)?;

    if !db::ptn::ptn_ada(db, ptn_id).await? {
        return Err(AppError::NotFound(format!(
            "ptn dengan id {ptn_id} tidak ditemukan"
        )));
    }

    let jenjang = jenjang.unwrap_or_default().trim();
    let prodi_rows = db::ptn::prodi_by_ptn(db, ptn_id, jenjang).await?;
    lengkapi_rujukan(db, prodi_rows, jalur).await
}

pub async fn detail_prodi(
    db: &DbPool,
    ptn_id: i64,
    prodi_id: i64,
) -> Result<ProdiDenganRujukan, AppError> {
    let Some(p) = db::ptn::detail_prodi(db, ptn_id, prodi_id).await? else {
        return Err(AppError::NotFound(format!(
            "prodi dengan id {prodi_id} pada ptn {ptn_id} tidak ditemukan"
        )));
    };

    let rujukan_rows = db::ptn::rujukan_prodi(db, prodi_id).await?;
    let metrik_rows = db::ptn::metrik_prodi(db, prodi_id).await?;

    let mut metrik_per_rujukan = petakan_metrik(metrik_rows);
    let rujukan = rujukan_rows
        .into_iter()
        .map(|r| buat_rujukan(r, &mut metrik_per_rujukan))
        .collect();

    Ok(ProdiDenganRujukan {
        id: p.id,
        ptn_id: p.ptn_id,
        ptn_nama: p.ptn_nama,
        nama: p.nama,
        jenjang: p.jenjang,
        rujukan,
    })
}

fn validasi_jalur(jalur: Option<&str>) -> Result<(), AppError> {
    if let Some(jalur) = jalur
        && !JALUR_VALID.contains(&jalur)
    {
        return Err(AppError::BadRequest(format!(
            "jalur '{jalur}' tidak dikenal (gunakan: snbp, snbt)"
        )));
    }
    Ok(())
}

async fn lengkapi_rujukan(
    db: &DbPool,
    prodi_rows: Vec<ProdiRow>,
    jalur: Option<&str>,
) -> Result<Vec<ProdiDenganRujukan>, AppError> {
    if prodi_rows.is_empty() {
        return Ok(vec![]);
    }

    let rujukan_rows: Vec<RujukanRow> = db::ptn::rujukan_terbaru(db, jalur).await?;
    let metrik_rows: Vec<MetrikRow> = db::ptn::metrik_rujukan_terbaru(db, jalur).await?;

    let mut metrik_per_rujukan = petakan_metrik(metrik_rows);
    let mut rujukan_per_prodi: HashMap<i64, Vec<Rujukan>> = HashMap::new();
    for r in rujukan_rows {
        let prodi_id = r.prodi_id;
        rujukan_per_prodi
            .entry(prodi_id)
            .or_default()
            .push(buat_rujukan(r, &mut metrik_per_rujukan));
    }

    Ok(prodi_rows
        .into_iter()
        .map(|p| ProdiDenganRujukan {
            rujukan: rujukan_per_prodi.remove(&p.id).unwrap_or_default(),
            id: p.id,
            ptn_id: p.ptn_id,
            ptn_nama: p.ptn_nama,
            nama: p.nama,
            jenjang: p.jenjang,
        })
        .collect())
}

fn petakan_metrik(metrik_rows: Vec<MetrikRow>) -> HashMap<i64, BTreeMap<String, f64>> {
    let mut metrik_per_rujukan: HashMap<i64, BTreeMap<String, f64>> = HashMap::new();
    for m in metrik_rows {
        metrik_per_rujukan
            .entry(m.rujukan_id)
            .or_default()
            .insert(m.metrik, m.nilai);
    }
    metrik_per_rujukan
}

fn buat_rujukan(
    r: RujukanRow,
    metrik_per_rujukan: &mut HashMap<i64, BTreeMap<String, f64>>,
) -> Rujukan {
    Rujukan {
        jalur: r.jalur,
        tahun: r.tahun,
        sumber: r.sumber,
        catatan: r.catatan,
        metrik: metrik_per_rujukan.remove(&r.id).unwrap_or_default(),
    }
}
