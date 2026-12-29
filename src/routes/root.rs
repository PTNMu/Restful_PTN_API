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
    pub message: String,
    pub docs: String,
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
        message: "Selamat datang di PTN Rest API".to_string(),
        docs: "Silahkan melihat dokumentasi di sini /docs".to_string(),
    })
}
