use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SumberBelajar {
    pub id: String,
    pub judul: String,
    pub url: String,
    pub penyedia: String,
    pub jenis: String,
    pub terakhir_dicek: String,
}
