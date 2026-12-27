use axum::{Json, Router, routing::get};
use serde::Serialize;
use utoipa::ToSchema;

pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/health", get(health))
}

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

/// Health check service
#[utoipa::path(
    get,
    path = "/ptn/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service berhasil tersambung!", body = HealthResponse)
    )
)]
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "ptn_rest_api".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
