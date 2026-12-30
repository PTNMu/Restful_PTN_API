use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header::CACHE_CONTROL},
};
use tower::ServiceExt;

use crate::{app, db};

async fn app_dengan_db() -> Router {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    app::create_router(pool)
}

#[tokio::test]
async fn data_get_diberi_cache_control() {
    let app = app_dengan_db().await;

    let response = app
        .clone()
        .oneshot(Request::builder().uri("/ptn").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(CACHE_CONTROL).unwrap(),
        "public, max-age=300"
    );
}

#[tokio::test]
async fn health_tidak_di_cache() {
    let app = app_dengan_db().await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/ptn/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get(CACHE_CONTROL).unwrap(), "no-store");
}
