use axum::{body::Body, http::Request};
use tower::ServiceExt;

use crate::routes::root;

#[tokio::test]
async fn root_returns_message() {
    let app = root::router::<()>();
    let response = app
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["service"], "ptn_rest_api");
    assert_eq!(json["docs"], "/docs");
    assert_eq!(json["health"], "/ptn/health");
    assert_eq!(json["ptn"], "/ptn");
}
