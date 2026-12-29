use axum::{Json, Router, routing::get};
use serde::Serialize;
use utoipa::ToSchema;

pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/", get(root))
}

#[derive(Serialize, ToSchema)]
pub struct RootResponse {
    pub service: String,
    pub message: String,
    pub docs: String,
    pub health: String,
    pub ptn: String,
}

#[utoipa::path(
    get,
    path = "/",
    tag = "Root",
    responses(
        (status = 200, description = "Pesan root API", body = RootResponse)
    )
)]
pub async fn root() -> Json<RootResponse> {
    Json(RootResponse {
        service: "ptn_rest_api".to_string(),
        message: "Selamat datang di PTN Rest API".to_string(),
        docs: "/docs".to_string(),
        health: "/ptn/health".to_string(),
        ptn: "/ptn".to_string(),
    })
}
