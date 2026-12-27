use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    app::AppState,
    error::AppError,
    models::{prodi::ProdiDenganRujukan, ptn::Ptn},
    services::ptn as ptn_service,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_ptn))
        .route("/prodi", get(cari_prodi))
        .route("/{id}/prodi", get(list_prodi_by_ptn))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProdiQuery {
    /// Filter jalur seleksi: `snbp` atau `snbt`
    pub jalur: Option<String>,
    /// Filter jenjang, mis. `S1`, `D4`
    pub jenjang: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CariQuery {
    /// Cari berdasarkan nama prodi (case-insensitive)
    pub nama: Option<String>,
    /// Filter jalur seleksi: `snbp` atau `snbt`
    pub jalur: Option<String>,
    /// Filter jenjang, mis. `S1`, `D4`
    pub jenjang: Option<String>,
}

/// Daftar PTN
#[utoipa::path(
    get,
    path = "/ptn",
    tag = "PTN",
    responses(
        (status = 200, description = "Daftar PTN", body = Vec<Ptn>),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_ptn(State(state): State<AppState>) -> Result<Json<Vec<Ptn>>, AppError> {
    Ok(Json(ptn_service::list_ptn(&state.db).await?))
}

/// Cari prodi lintas PTN
#[utoipa::path(
    get,
    path = "/ptn/prodi",
    tag = "PTN",
    params(CariQuery),
    responses(
        (status = 200, description = "Daftar prodi", body = Vec<ProdiDenganRujukan>),
        (status = 400, description = "Parameter jalur tidak valid", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn cari_prodi(
    State(state): State<AppState>,
    Query(query): Query<CariQuery>,
) -> Result<Json<Vec<ProdiDenganRujukan>>, AppError> {
    let prodi = ptn_service::cari_prodi(
        &state.db,
        query.nama.as_deref(),
        query.jenjang.as_deref(),
        query.jalur.as_deref(),
    )
    .await?;
    Ok(Json(prodi))
}

/// Daftar prodi pada PTN (termasuk rujukan terbaru per jalur)
#[utoipa::path(
    get,
    path = "/ptn/{id}/prodi",
    tag = "PTN",
    params(
        ("id" = i64, Path, description = "ID PTN"),
        ProdiQuery
    ),
    responses(
        (status = 200, description = "Daftar prodi", body = Vec<ProdiDenganRujukan>),
        (status = 400, description = "Parameter jalur tidak valid", body = crate::error::ErrorBody),
        (status = 404, description = "PTN tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_prodi_by_ptn(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(query): Query<ProdiQuery>,
) -> Result<Json<Vec<ProdiDenganRujukan>>, AppError> {
    let prodi = ptn_service::list_prodi_by_ptn(
        &state.db,
        id,
        query.jenjang.as_deref(),
        query.jalur.as_deref(),
    )
    .await?;
    Ok(Json(prodi))
}
