use std::collections::{BTreeMap, HashMap};

use crate::{
    db::{
        self, DbPool,
        prodi_data::{ProdiDataRow, ProdiMetrikRow},
        ptn::ProdiRow,
        rujukan::{MetrikRow, RujukanRow},
        rumpun::{RumpunDataRow, RumpunMetrikRow},
    },
    error::AppError,
    models::{
        prodi::{DetailProdi, ProdiDenganRujukan, ProdiPage, Rujukan},
        ptn::Ptn,
        rumpun::{ProdiRingkas, RumpunDenganData, RumpunInfo},
    },
    services::{metrik::JALUR_VALID, paginasi::Paginasi},
};

pub async fn list_ptn(db: &DbPool, nama: Option<&str>) -> Result<Vec<Ptn>, AppError> {
    let nama = nama.unwrap_or_default().trim();
    db::ptn::list_ptn(db, nama).await
}

pub async fn cari_prodi(
    db: &DbPool,
    nama: Option<&str>,
    jenjang: Option<&str>,
    jalur: Option<&str>,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<ProdiPage, AppError> {
    validasi_jalur(jalur)?;
    let pag = Paginasi::baru(page, per_page)?;
    let nama = nama.unwrap_or_default().trim();
    let jenjang = jenjang.unwrap_or_default().trim();
    let (prodi_rows, total) =
        db::ptn::cari_prodi(db, nama, jenjang, pag.limit(), pag.offset()).await?;
    halaman_prodi(db, prodi_rows, total, jalur, pag).await
}

pub async fn list_prodi_by_ptn(
    db: &DbPool,
    ptn_id: i64,
    jenjang: Option<&str>,
    jalur: Option<&str>,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<ProdiPage, AppError> {
    validasi_jalur(jalur)?;
    let pag = Paginasi::baru(page, per_page)?;
    pastikan_ptn_ada(db, ptn_id).await?;
    let jenjang = jenjang.unwrap_or_default().trim();
    let (prodi_rows, total) =
        db::ptn::prodi_by_ptn(db, ptn_id, jenjang, pag.limit(), pag.offset()).await?;
    halaman_prodi(db, prodi_rows, total, jalur, pag).await
}

pub async fn detail_prodi(
    db: &DbPool,
    ptn_id: i64,
    prodi_id: i64,
) -> Result<DetailProdi, AppError> {
    let Some(p) = db::ptn::detail_prodi(db, ptn_id, prodi_id).await? else {
        return Err(AppError::NotFound(format!(
            "prodi dengan id {prodi_id} pada ptn {ptn_id} tidak ditemukan"
        )));
    };

    let rujukan_rows = db::rujukan::rujukan_prodi(db, prodi_id).await?;
    let metrik_rows = db::rujukan::metrik_prodi(db, prodi_id).await?;
    let mut metrik_per_rujukan = petakan_metrik(metrik_rows);
    let rujukan = rujukan_rows
        .into_iter()
        .map(|r| buat_rujukan(r, &mut metrik_per_rujukan))
        .collect();

    let (rumpun, mut data_resmi) = match db::rumpun::rumpun_by_prodi(db, prodi_id).await? {
        Some(r) => {
            let data_rows = db::rumpun::rumpun_data_by_rumpun(db, r.id).await?;
            let metrik_rows = db::rumpun::metrik_rumpun_by_rumpun(db, r.id).await?;
            let mut metrik_rumpun = petakan_metrik_rumpun(metrik_rows);
            let data_resmi = data_rows
                .into_iter()
                .map(|d| buat_data_rumpun(d, &mut metrik_rumpun))
                .collect();
            (
                Some(RumpunInfo {
                    kode: r.kode,
                    nama: r.nama,
                }),
                data_resmi,
            )
        }
        None => (None, vec![]),
    };

    let prodi_data_rows = db::prodi_data::data_by_prodi(db, prodi_id).await?;
    let prodi_metrik_rows = db::prodi_data::metrik_by_prodi(db, prodi_id).await?;
    let mut metrik_prodi = petakan_metrik_prodi(prodi_metrik_rows);
    data_resmi.extend(
        prodi_data_rows
            .into_iter()
            .map(|d| buat_data_prodi(d, &mut metrik_prodi)),
    );

    Ok(DetailProdi {
        id: p.id,
        ptn_id: p.ptn_id,
        ptn_nama: p.ptn_nama,
        nama: p.nama,
        jenjang: p.jenjang,
        rumpun,
        data_resmi,
        rujukan,
    })
}

pub async fn list_rumpun_by_ptn(
    db: &DbPool,
    ptn_id: i64,
) -> Result<Vec<RumpunDenganData>, AppError> {
    pastikan_ptn_ada(db, ptn_id).await?;

    let rumpun_rows = db::rumpun::rumpun_by_ptn(db, ptn_id).await?;
    if rumpun_rows.is_empty() {
        return Ok(vec![]);
    }

    let prodi_rows = db::rumpun::prodi_rumpun_by_ptn(db, ptn_id).await?;
    let mut prodi_per_rumpun: HashMap<i64, Vec<ProdiRingkas>> = HashMap::new();
    for p in prodi_rows {
        prodi_per_rumpun
            .entry(p.rumpun_id)
            .or_default()
            .push(ProdiRingkas {
                id: p.id,
                nama: p.nama,
                jenjang: p.jenjang,
            });
    }

    let data_rows = db::rumpun::rumpun_data_by_ptn(db, ptn_id).await?;
    let metrik_rows = db::rumpun::metrik_rumpun_by_ptn(db, ptn_id).await?;
    let mut metrik_rumpun = petakan_metrik_rumpun(metrik_rows);
    let mut data_per_rumpun: HashMap<i64, Vec<Rujukan>> = HashMap::new();
    for d in data_rows {
        let rumpun_id = d.rumpun_id;
        data_per_rumpun
            .entry(rumpun_id)
            .or_default()
            .push(buat_data_rumpun(d, &mut metrik_rumpun));
    }

    Ok(rumpun_rows
        .into_iter()
        .map(|r| RumpunDenganData {
            prodi: prodi_per_rumpun.remove(&r.id).unwrap_or_default(),
            data_resmi: data_per_rumpun.remove(&r.id).unwrap_or_default(),
            id: r.id,
            kode: r.kode,
            nama: r.nama,
        })
        .collect())
}

async fn pastikan_ptn_ada(db: &DbPool, ptn_id: i64) -> Result<(), AppError> {
    if !db::ptn::ptn_ada(db, ptn_id).await? {
        return Err(AppError::NotFound(format!(
            "ptn dengan id {ptn_id} tidak ditemukan"
        )));
    }
    Ok(())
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

async fn halaman_prodi(
    db: &DbPool,
    prodi_rows: Vec<ProdiRow>,
    total: i64,
    jalur: Option<&str>,
    pag: Paginasi,
) -> Result<ProdiPage, AppError> {
    let mut rujukan_per_prodi: HashMap<i64, Vec<Rujukan>> = HashMap::new();
    if !prodi_rows.is_empty() {
        let prodi_ids: Vec<i64> = prodi_rows.iter().map(|p| p.id).collect();
        let rujukan_rows = db::rujukan::rujukan_terbaru(db, jalur, &prodi_ids).await?;
        let metrik_rows = db::rujukan::metrik_rujukan_terbaru(db, jalur, &prodi_ids).await?;
        let mut metrik_per_rujukan = petakan_metrik(metrik_rows);
        for r in rujukan_rows {
            let prodi_id = r.prodi_id;
            rujukan_per_prodi
                .entry(prodi_id)
                .or_default()
                .push(buat_rujukan(r, &mut metrik_per_rujukan));
        }
    }

    let data = prodi_rows
        .into_iter()
        .map(|p| ProdiDenganRujukan {
            rujukan: rujukan_per_prodi.remove(&p.id).unwrap_or_default(),
            id: p.id,
            ptn_id: p.ptn_id,
            ptn_nama: p.ptn_nama,
            nama: p.nama,
            jenjang: p.jenjang,
        })
        .collect();
    Ok(pag.ke_prodi_page(data, total))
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

fn petakan_metrik_rumpun(metrik_rows: Vec<RumpunMetrikRow>) -> HashMap<i64, BTreeMap<String, f64>> {
    let mut metrik_per_data: HashMap<i64, BTreeMap<String, f64>> = HashMap::new();
    for m in metrik_rows {
        metrik_per_data
            .entry(m.data_id)
            .or_default()
            .insert(m.metrik, m.nilai);
    }
    metrik_per_data
}

fn petakan_metrik_prodi(metrik_rows: Vec<ProdiMetrikRow>) -> HashMap<i64, BTreeMap<String, f64>> {
    let mut metrik_per_data: HashMap<i64, BTreeMap<String, f64>> = HashMap::new();
    for m in metrik_rows {
        metrik_per_data
            .entry(m.data_id)
            .or_default()
            .insert(m.metrik, m.nilai);
    }
    metrik_per_data
}

fn buat_rujukan(
    r: RujukanRow,
    metrik_per_rujukan: &mut HashMap<i64, BTreeMap<String, f64>>,
) -> Rujukan {
    Rujukan {
        jalur: r.jalur,
        tahun: r.tahun,
        status: r.status,
        sumber: r.sumber,
        diakses_pada: r.diakses_pada,
        catatan: r.catatan,
        metrik: metrik_per_rujukan.remove(&r.id).unwrap_or_default(),
    }
}

fn buat_data_rumpun(
    d: RumpunDataRow,
    metrik_per_data: &mut HashMap<i64, BTreeMap<String, f64>>,
) -> Rujukan {
    Rujukan {
        jalur: d.jalur,
        tahun: d.tahun,
        status: d.status,
        sumber: d.sumber,
        diakses_pada: d.diakses_pada,
        catatan: d.catatan,
        metrik: metrik_per_data.remove(&d.id).unwrap_or_default(),
    }
}

fn buat_data_prodi(
    d: ProdiDataRow,
    metrik_per_data: &mut HashMap<i64, BTreeMap<String, f64>>,
) -> Rujukan {
    Rujukan {
        jalur: d.jalur,
        tahun: d.tahun,
        status: d.status,
        sumber: d.sumber,
        diakses_pada: d.diakses_pada,
        catatan: d.catatan,
        metrik: metrik_per_data.remove(&d.id).unwrap_or_default(),
    }
}
