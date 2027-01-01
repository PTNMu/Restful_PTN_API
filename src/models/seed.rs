use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedData {
    #[serde(default)]
    pub ptn: Vec<PtnSeed>,
    #[serde(default)]
    pub prodi: Vec<ProdiSeed>,
    #[serde(default)]
    pub rumpun: Vec<RumpunSeed>,
    #[serde(default)]
    pub prodi_rumpun: Vec<ProdiRumpunSeed>,
    #[serde(default)]
    pub rumpun_data: Vec<RumpunDataSeed>,
    #[serde(default)]
    pub prodi_data: Vec<ProdiDataSeed>,
    #[serde(default)]
    pub rujukan: Vec<RujukanSeed>,
    #[serde(default)]
    pub sumber_belajar: Vec<SumberBelajarSeed>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PtnSeed {
    pub id: i64,
    pub nama: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProdiSeed {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RumpunSeed {
    pub id: i64,
    pub ptn_id: i64,
    pub kode: String,
    pub nama: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProdiRumpunSeed {
    pub prodi_id: i64,
    pub rumpun_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RumpunDataSeed {
    pub rumpun_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    #[serde(default)]
    pub catatan: Option<String>,
    #[serde(default)]
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProdiDataSeed {
    pub prodi_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    #[serde(default)]
    pub catatan: Option<String>,
    #[serde(default)]
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RujukanSeed {
    pub prodi_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    #[serde(default)]
    pub catatan: Option<String>,
    #[serde(default)]
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SumberBelajarSeed {
    pub id: String,
    pub topik: Vec<String>,
    pub judul: String,
    pub url: String,
    pub penyedia: String,
    pub jenis: String,
    pub bahasa: String,
    pub gratis: bool,
    #[serde(default)]
    pub catatan: Option<String>,
    pub terakhir_dicek: String,
}
