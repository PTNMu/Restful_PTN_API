use axum::{
    Router,
    extract::Request,
    http::{
        Method,
        header::{CACHE_CONTROL, HeaderValue},
    },
    middleware::{self, Next},
    response::Response,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{db::DbPool, error::AppError, routes};

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::root::root,
        routes::health::health,
        routes::ptn::list_ptn,
        routes::ptn::cari_prodi,
        routes::ptn::list_prodi_by_ptn,
        routes::ptn::detail_prodi,
        routes::ptn::list_rumpun_by_ptn,
        routes::ptn::bandingkan_nilai,
    ),
    components(schemas(
        routes::root::RootResponse,
        routes::health::HealthResponse,
        crate::models::ptn::Ptn,
        crate::models::paginasi::PaginationMeta,
        crate::models::prodi::Prodi,
        crate::models::prodi::Rujukan,
        crate::models::prodi::ProdiDenganRujukan,
        crate::models::prodi::ProdiPage,
        crate::models::prodi::DetailProdi,
        crate::models::rumpun::RumpunInfo,
        crate::models::rumpun::ProdiRingkas,
        crate::models::rumpun::RumpunDenganData,
        crate::models::bandingkan::BandingkanRequest,
        crate::models::bandingkan::BandingkanResponse,
        crate::models::bandingkan::NilaiUser,
        crate::models::bandingkan::ReferensiBandingkan,
        crate::models::bandingkan::FokusBelajar,
        crate::models::sumber_belajar::SumberBelajar,
        crate::error::ErrorBody,
        crate::error::ErrorDetail,
    )),
    tags(
        (name = "Root", description = "Informasi API"),
        (name = "Health", description = "Health check"),
        (name = "PTN", description = "Data PTN dan prodi")
    ),
    info(
        title = "PTN REST API",
        version = "0.1.0",
        description = "API data PTN dengan provenance: data resmi per rumpun/prodi dan rujukan historis dipisahkan. Hasil bersifat estimasi, bukan hasil resmi seleksi."
    )
)]
pub struct ApiDoc;

pub fn create_router(db: DbPool) -> Router {
    let state = AppState { db };

    let api = Router::new()
        .merge(routes::health::router())
        .merge(routes::ptn::router())
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed);

    Router::new()
        .merge(routes::root::router())
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/ptn", api)
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(middleware::from_fn(cache_headers))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn route_not_found() -> AppError {
    AppError::NotFound("route tidak ditemukan".to_string())
}

async fn method_not_allowed() -> AppError {
    AppError::MethodNotAllowed("method tidak didukung".to_string())
}

async fn cache_headers(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_owned();
    let mut response = next.run(req).await;

    if method == Method::GET {
        if path == "/ptn/health" {
            response
                .headers_mut()
                .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        } else if response.status().is_success()
            && (path == "/" || path == "/ptn" || path.starts_with("/ptn/"))
        {
            response.headers_mut().insert(
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=300"),
            );
        }
    }

    response
}
