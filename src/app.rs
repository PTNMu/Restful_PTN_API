use std::sync::Arc;

use axum::Router;
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{config::Config, db::DbPool, routes};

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
        crate::models::prodi::Prodi,
        crate::models::prodi::Rujukan,
        crate::models::prodi::ProdiDenganRujukan,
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

pub fn create_router(config: &Config, db: DbPool) -> Router {
    let governor_conf = Arc::new(
        GovernorConfigBuilder::default()
            // Di belakang proxy platform, peer IP adalah IP proxy; header XFF hanya untuk rate limit best-effort.
            .key_extractor(SmartIpKeyExtractor)
            .per_second(config.rate_limit_per_second)
            .burst_size(config.rate_limit_burst)
            .finish()
            .expect("konfigurasi rate limit harus valid"),
    );

    let state = AppState { db };

    let api = Router::new()
        .merge(routes::health::router())
        .merge(routes::ptn::router());

    Router::new()
        .merge(routes::root::router())
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/ptn", api)
        .layer(GovernorLayer::new(governor_conf))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
