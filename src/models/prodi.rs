use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

use crate::models::paginasi::PaginationMeta;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Prodi {
    pub id: i64,
    pub ptn_id: i64,
    pub nama: String,
    pub jenjang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Rujukan {
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    pub catatan: Option<String>,
    pub metrik: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProdiDenganRujukan {
    pub id: i64,
    pub ptn_id: i64,
    pub ptn_nama: String,
    pub nama: String,
    pub jenjang: String,
    pub rujukan: Vec<Rujukan>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProdiPage {
    pub data: Vec<ProdiDenganRujukan>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DetailProdi {
    pub id: i64,
    pub ptn_id: i64,
    pub ptn_nama: String,
    pub nama: String,
    pub jenjang: String,
    pub rumpun: Option<crate::models::rumpun::RumpunInfo>,
    pub data_resmi: Vec<Rujukan>,
    pub rujukan: Vec<Rujukan>,
}
