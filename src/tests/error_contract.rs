use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::Value;
use tower::ServiceExt;

use crate::{app, db};

async fn app_kosong() -> Router {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    app::create_router(pool)
}

async fn request_json(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    let body = Body::from(body.unwrap_or("").to_string());
    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn path_param_tidak_valid_mengembalikan_error_body_json() {
    let app = app_kosong().await;
    let kasus = [
        ("GET", "/ptn/abc/prodi", None),
        ("GET", "/ptn/abc/rumpun", None),
        ("GET", "/ptn/1/prodi/xyz", None),
        (
            "POST",
            "/ptn/abc/prodi/10/bandingkan",
            Some(r#"{"jalur":"snbp","rata_rata_rapor":80}"#),
        ),
        (
            "POST",
            "/ptn/1/prodi/xyz/bandingkan",
            Some(r#"{"jalur":"snbp","rata_rata_rapor":80}"#),
        ),
    ];
    for (method, uri, body) in kasus {
        let (status, json) = request_json(&app, method, uri, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "gagal pada {method} {uri}");
        assert_eq!(json["error"]["code"], "BAD_REQUEST", "gagal pada {uri}");
    }
}

#[tokio::test]
async fn route_tidak_dikenal_mengembalikan_404_json() {
    let app = app_kosong().await;
    for uri in ["/rute-tidak-ada", "/ptn/rute-tidak-ada"] {
        let (status, json) = request_json(&app, "GET", uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "gagal pada {uri}");
        assert_eq!(json["error"]["code"], "NOT_FOUND", "gagal pada {uri}");
    }
}

#[tokio::test]
async fn method_tidak_didukung_mengembalikan_405_json() {
    let app = app_kosong().await;
    for (method, uri) in [
        ("POST", "/ptn/health"),
        ("DELETE", "/ptn"),
        ("POST", "/"),
        ("PUT", "/ptn/1/prodi/10"),
    ] {
        let (status, json) = request_json(&app, method, uri, None).await;
        assert_eq!(
            status,
            StatusCode::METHOD_NOT_ALLOWED,
            "gagal pada {method} {uri}"
        );
        assert_eq!(
            json["error"]["code"], "METHOD_NOT_ALLOWED",
            "gagal pada {uri}"
        );
    }
}
