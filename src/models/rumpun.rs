use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::models::prodi::Rujukan;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RumpunInfo {
    pub kode: String,
    pub nama: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProdiRingkas {
    pub id: i64,
    pub nama: String,
    pub jenjang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RumpunDenganData {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub prodi: Vec<ProdiRingkas>,
    pub data_resmi: Vec<Rujukan>,
}
