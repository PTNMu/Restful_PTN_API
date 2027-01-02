use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    routing::{get, post},
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{
    app::AppState,
    error::AppError,
    models::{
        bandingkan::{BandingkanRequest, BandingkanResponse},
        prodi::{DetailProdi, ProdiPage},
        ptn::Ptn,
        rumpun::RumpunDenganData,
    },
    services::{bandingkan as bandingkan_service, ptn as ptn_service},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_ptn))
        .route("/prodi", get(cari_prodi))
        .route("/{id}/prodi", get(list_prodi_by_ptn))
        .route("/{id}/prodi/{prodi_id}", get(detail_prodi))
        .route("/{id}/prodi/{prodi_id}/bandingkan", post(bandingkan_nilai))
        .route("/{id}/rumpun", get(list_rumpun_by_ptn))
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PtnQuery {
    /// Cari berdasarkan nama PTN (case-insensitive, substring)
    pub nama: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ProdiQuery {
    /// Filter jalur seleksi: `snbp` atau `snbt`
    pub jalur: Option<String>,
    /// Filter jenjang, mis. `S1`, `D4`
    pub jenjang: Option<String>,
    /// Nomor halaman (mulai dari 1, default 1)
    #[param(minimum = 1)]
    pub page: Option<u32>,
    /// Jumlah item per halaman (1-100, default 20)
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct CariQuery {
    /// Cari berdasarkan nama prodi (case-insensitive)
    pub nama: Option<String>,
    /// Filter jalur seleksi: `snbp` atau `snbt`
    pub jalur: Option<String>,
    /// Filter jenjang, mis. `S1`, `D4`
    pub jenjang: Option<String>,
    /// Nomor halaman (mulai dari 1, default 1)
    #[param(minimum = 1)]
    pub page: Option<u32>,
    /// Jumlah item per halaman (1-100, default 20)
    #[param(minimum = 1, maximum = 100)]
    pub per_page: Option<u32>,
}

/// Daftar PTN
#[utoipa::path(
    get,
    path = "/ptn",
    tag = "PTN",
    params(PtnQuery),
    responses(
        (status = 200, description = "Daftar PTN", body = Vec<Ptn>),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_ptn(
    State(state): State<AppState>,
    query: Result<Query<PtnQuery>, QueryRejection>,
) -> Result<Json<Vec<Ptn>>, AppError> {
    let Query(query) = query.map_err(|e| AppError::BadRequest(e.body_text()))?;
    Ok(Json(
        ptn_service::list_ptn(&state.db, query.nama.as_deref()).await?,
    ))
}

/// Cari prodi lintas PTN
#[utoipa::path(
    get,
    path = "/ptn/prodi",
    tag = "PTN",
    params(CariQuery),
    responses(
        (status = 200, description = "Halaman daftar prodi", body = ProdiPage),
        (status = 400, description = "Parameter tidak valid", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn cari_prodi(
    State(state): State<AppState>,
    query: Result<Query<CariQuery>, QueryRejection>,
) -> Result<Json<ProdiPage>, AppError> {
    let Query(query) = query.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let prodi = ptn_service::cari_prodi(
        &state.db,
        query.nama.as_deref(),
        query.jenjang.as_deref(),
        query.jalur.as_deref(),
        query.page,
        query.per_page,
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
        (status = 200, description = "Halaman daftar prodi", body = ProdiPage),
        (status = 400, description = "Parameter tidak valid", body = crate::error::ErrorBody),
        (status = 404, description = "PTN tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_prodi_by_ptn(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<ProdiQuery>, QueryRejection>,
) -> Result<Json<ProdiPage>, AppError> {
    let Path(id) = path.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let Query(query) = query.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let prodi = ptn_service::list_prodi_by_ptn(
        &state.db,
        id,
        query.jenjang.as_deref(),
        query.jalur.as_deref(),
        query.page,
        query.per_page,
    )
    .await?;
    Ok(Json(prodi))
}

/// Detail prodi beserta rumpun, data resmi, dan rujukan historis
#[utoipa::path(
    get,
    path = "/ptn/{id}/prodi/{prodi_id}",
    tag = "PTN",
    params(
        ("id" = i64, Path, description = "ID PTN"),
        ("prodi_id" = i64, Path, description = "ID prodi")
    ),
    responses(
        (status = 200, description = "Detail prodi", body = DetailProdi),
        (status = 404, description = "PTN atau prodi tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn detail_prodi(
    State(state): State<AppState>,
    path: Result<Path<(i64, i64)>, PathRejection>,
) -> Result<Json<DetailProdi>, AppError> {
    let Path((id, prodi_id)) = path.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let prodi = ptn_service::detail_prodi(&state.db, id, prodi_id).await?;
    Ok(Json(prodi))
}

/// Daftar rumpun/fakultas pada PTN beserta prodi dan data resmi
#[utoipa::path(
    get,
    path = "/ptn/{id}/rumpun",
    tag = "PTN",
    params(("id" = i64, Path, description = "ID PTN")),
    responses(
        (status = 200, description = "Daftar rumpun", body = Vec<RumpunDenganData>),
        (status = 404, description = "PTN tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn list_rumpun_by_ptn(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<Vec<RumpunDenganData>>, AppError> {
    let Path(id) = path.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let rumpun = ptn_service::list_rumpun_by_ptn(&state.db, id).await?;
    Ok(Json(rumpun))
}

/// Bandingkan nilai user dengan rujukan prodi dan beri saran belajar
#[utoipa::path(
    post,
    path = "/ptn/{id}/prodi/{prodi_id}/bandingkan",
    tag = "PTN",
    params(
        ("id" = i64, Path, description = "ID PTN"),
        ("prodi_id" = i64, Path, description = "ID prodi")
    ),
    request_body = BandingkanRequest,
    responses(
        (status = 200, description = "Hasil perbandingan dan saran belajar", body = BandingkanResponse),
        (status = 400, description = "Request tidak valid", body = crate::error::ErrorBody),
        (status = 404, description = "PTN atau prodi tidak ditemukan", body = crate::error::ErrorBody),
        (status = 500, description = "Internal error", body = crate::error::ErrorBody)
    )
)]
pub async fn bandingkan_nilai(
    State(state): State<AppState>,
    path: Result<Path<(i64, i64)>, PathRejection>,
    payload: Result<Json<BandingkanRequest>, JsonRejection>,
) -> Result<Json<BandingkanResponse>, AppError> {
    let Path((id, prodi_id)) = path.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let Json(req) = payload.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let hasil = bandingkan_service::bandingkan(&state.db, id, prodi_id, req).await?;
    Ok(Json(hasil))
}
