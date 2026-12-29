use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::models::sumber_belajar::SumberBelajar;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BandingkanRequest {
    /// `snbp` atau `snbt`
    pub jalur: String,
    #[serde(default)]
    pub rata_rata_rapor: Option<f64>,
    #[serde(default)]
    pub skor: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema, Default)]
pub struct NilaiUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rata_rata_rapor: Option<f64>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub skor: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReferensiBandingkan {
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    pub catatan: Option<String>,
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FokusBelajar {
    pub kode: String,
    pub topik: String,
    pub nilai_user: f64,
    pub nilai_referensi: Option<f64>,
    pub selisih: Option<f64>,
    pub alasan: String,
    pub saran: String,
    pub sumber_belajar: Vec<SumberBelajar>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BandingkanResponse {
    pub ptn_id: i64,
    pub prodi_id: i64,
    pub jalur: String,
    pub status_referensi: String,
    pub nilai_user: NilaiUser,
    pub referensi: Option<ReferensiBandingkan>,
    pub posisi: Option<String>,
    pub selisih: Option<f64>,
    pub fokus: Vec<FokusBelajar>,
    pub catatan: String,
}
