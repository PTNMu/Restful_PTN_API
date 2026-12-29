use std::collections::BTreeMap;

use crate::{
    db::{self, DbPool, rujukan::RujukanRow, sumber_belajar::SumberBelajarRow},
    error::AppError,
    models::{
        bandingkan::{
            BandingkanRequest, BandingkanResponse, FokusBelajar, NilaiUser, ReferensiBandingkan,
        },
        sumber_belajar::SumberBelajar,
    },
    services::metrik::{JALUR_VALID, rentang_metrik},
};

use super::saran::{Kandidat, pilih_kandidat};

const MAKS_SUMBER: i64 = 2;
const CATATAN_DASAR: &str = "Saran belajar adalah panduan tambahan, bukan jaminan kelulusan.";

pub async fn bandingkan(
    db: &DbPool,
    ptn_id: i64,
    prodi_id: i64,
    req: BandingkanRequest,
) -> Result<BandingkanResponse, AppError> {
    validasi_request(&req)?;
    if db::ptn::detail_prodi(db, ptn_id, prodi_id).await?.is_none() {
        return Err(AppError::NotFound(format!(
            "prodi dengan id {prodi_id} pada ptn {ptn_id} tidak ditemukan"
        )));
    }

    let nilai_user = buat_nilai_user(&req);
    let Some(r) = db::rujukan::rujukan_prodi_terbaru(db, prodi_id, &req.jalur).await? else {
        return Ok(BandingkanResponse {
            ptn_id,
            prodi_id,
            jalur: req.jalur,
            status_referensi: "belum_tersedia".to_string(),
            nilai_user,
            referensi: None,
            posisi: None,
            selisih: None,
            fokus: vec![],
            catatan: "Data rujukan nilai untuk prodi/jalur ini belum tersedia; sistem tidak menilai kurang atau lebih.".to_string(),
        });
    };

    let referensi = buat_referensi(db, r).await?;
    let (posisi, selisih) = hitung_posisi(&req, &referensi.metrik);
    let kandidat = pilih_kandidat(&req, &referensi.metrik);
    let (fokus, ada_tanpa_sumber) = buat_fokus(db, kandidat).await?;
    let catatan = buat_catatan(&req, posisi.as_deref(), fokus.is_empty(), ada_tanpa_sumber);

    Ok(BandingkanResponse {
        ptn_id,
        prodi_id,
        jalur: req.jalur,
        status_referensi: "tersedia".to_string(),
        nilai_user,
        referensi: Some(referensi),
        posisi,
        selisih,
        fokus,
        catatan,
    })
}

fn validasi_request(req: &BandingkanRequest) -> Result<(), AppError> {
    if !JALUR_VALID.contains(&req.jalur.as_str()) {
        return Err(AppError::BadRequest(format!(
            "jalur '{}' tidak dikenal (gunakan: snbp, snbt)",
            req.jalur
        )));
    }

    match req.jalur.as_str() {
        "snbp" => {
            if !req.skor.is_empty() {
                return Err(AppError::BadRequest(
                    "skor hanya untuk jalur snbt".to_string(),
                ));
            }
            let Some(rata) = req.rata_rata_rapor else {
                return Err(AppError::BadRequest(
                    "rata_rata_rapor wajib untuk jalur snbp".to_string(),
                ));
            };
            validasi_rentang("rata_rata_rapor", rata, 0.0, 100.0)?;
        }
        "snbt" => {
            if req.rata_rata_rapor.is_some() {
                return Err(AppError::BadRequest(
                    "rata_rata_rapor hanya untuk jalur snbp".to_string(),
                ));
            }
            if req.skor.is_empty() {
                return Err(AppError::BadRequest(
                    "skor wajib diisi untuk jalur snbt".to_string(),
                ));
            }
            for (metrik, nilai) in &req.skor {
                let rentang = rentang_metrik("snbt", 2026, metrik)
                    .or_else(|| rentang_metrik("snbt", 2027, metrik));
                let Some((min, max)) = rentang else {
                    return Err(AppError::BadRequest(format!(
                        "metrik snbt '{metrik}' tidak dikenal"
                    )));
                };
                validasi_rentang(metrik, *nilai, min, max)?;
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn validasi_rentang(nama: &str, nilai: f64, min: f64, max: f64) -> Result<(), AppError> {
    if !nilai.is_finite() || nilai < min || nilai > max {
        return Err(AppError::BadRequest(format!(
            "{nama} harus berada pada rentang {min}-{max}"
        )));
    }
    Ok(())
}

fn buat_nilai_user(req: &BandingkanRequest) -> NilaiUser {
    NilaiUser {
        rata_rata_rapor: req.rata_rata_rapor,
        skor: req.skor.clone(),
    }
}

async fn buat_referensi(db: &DbPool, r: RujukanRow) -> Result<ReferensiBandingkan, AppError> {
    let metrik: BTreeMap<String, f64> = db::rujukan::metrik_rujukan(db, r.id)
        .await?
        .into_iter()
        .map(|m| (m.metrik, m.nilai))
        .collect();
    Ok(ReferensiBandingkan {
        tahun: r.tahun,
        status: r.status,
        sumber: r.sumber,
        diakses_pada: r.diakses_pada,
        catatan: r.catatan,
        metrik,
    })
}

fn hitung_posisi(
    req: &BandingkanRequest,
    metrik_ref: &BTreeMap<String, f64>,
) -> (Option<String>, Option<f64>) {
    let (metrik_utama, nilai_user) = if req.jalur == "snbp" {
        ("rata_rata_rapor", req.rata_rata_rapor)
    } else {
        ("skor_total", req.skor.get("skor_total").copied())
    };
    let (Some(nilai_user), Some(&nilai_ref)) = (nilai_user, metrik_ref.get(metrik_utama)) else {
        return (None, None);
    };
    let selisih = nilai_user - nilai_ref;
    let posisi = if selisih > 0.0 {
        "di_atas"
    } else if selisih < 0.0 {
        "di_bawah"
    } else {
        "setara"
    };
    (Some(posisi.to_string()), Some(selisih))
}

async fn buat_fokus(
    db: &DbPool,
    kandidat: Vec<Kandidat>,
) -> Result<(Vec<FokusBelajar>, bool), AppError> {
    let mut fokus = Vec::with_capacity(kandidat.len());
    let mut ada_tanpa_sumber = false;
    for k in kandidat {
        let sumber: Vec<SumberBelajar> = db::sumber_belajar::by_topik(db, &k.kode, MAKS_SUMBER)
            .await?
            .into_iter()
            .map(buat_sumber_belajar)
            .collect();
        if sumber.is_empty() {
            ada_tanpa_sumber = true;
        }
        fokus.push(FokusBelajar {
            kode: k.kode,
            topik: k.topik,
            nilai_user: k.nilai_user,
            nilai_referensi: k.nilai_referensi,
            selisih: k.selisih,
            alasan: k.alasan,
            saran: k.saran,
            sumber_belajar: sumber,
        });
    }
    Ok((fokus, ada_tanpa_sumber))
}

fn buat_sumber_belajar(row: SumberBelajarRow) -> SumberBelajar {
    SumberBelajar {
        id: row.id,
        judul: row.judul,
        url: row.url,
        penyedia: row.penyedia,
        jenis: row.jenis,
        terakhir_dicek: row.terakhir_dicek,
    }
}

fn buat_catatan(
    req: &BandingkanRequest,
    posisi: Option<&str>,
    fokus_kosong: bool,
    ada_tanpa_sumber: bool,
) -> String {
    if req.jalur == "snbp" {
        return "Jalur SNBP tidak memiliki tes tulis; endpoint ini hanya membandingkan rata-rata rapor dengan rujukan. Saran belajar tersedia untuk jalur SNBT.".to_string();
    }
    let mut catatan = String::from(CATATAN_DASAR);
    if posisi == Some("di_bawah") && fokus_kosong {
        catatan.push_str(" Isi skor subtes agar fokus belajar bisa dipilih.");
    }
    if ada_tanpa_sumber {
        catatan.push_str(" Belum ada sumber belajar terkurasi untuk sebagian fokus.");
    }
    catatan
}
