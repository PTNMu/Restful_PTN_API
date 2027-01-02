use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use crate::{app::AppState, db, routes::ptn};

async fn app_dengan_data() -> Router {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO ptn (id, nama) VALUES
         (1, 'Universitas Indonesia'),
         (2, 'Institut Teknologi Bandung'),
         (3, 'Universitas Gadjah Mada')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO prodi (id, ptn_id, nama, jenjang) VALUES
         (10, 1, 'Informatika', 'S1'),
         (11, 1, 'Manajemen', 'S1')",
    )
    .execute(&pool)
    .await
    .unwrap();

    ptn::router().with_state(AppState { db: pool })
}

async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[tokio::test]
async fn cari_ptn_memakai_fts_dan_fallback_pendek() {
    let app = app_dengan_data().await;

    let (status, json) = get_json(&app, "/?nama=TEKNOLOGI").await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = json
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["nama"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Institut Teknologi Bandung"]);

    let (_, json) = get_json(&app, "/?nama=gi").await;
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["id"], 2);

    let (status, json) = get_json(&app, "/?nama=a%22b").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json.as_array().unwrap().len(), 0);

    for uri in ["/?nama=%25", "/?nama=_", "/?nama=%5C"] {
        let (status, json) = get_json(&app, uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json.as_array().unwrap().len(), 0, "gagal pada {uri}");
    }
}

#[tokio::test]
async fn cari_prodi_memakai_fts_dan_fallback_pendek() {
    let app = app_dengan_data().await;

    let (status, json) = get_json(&app, "/prodi?nama=FORMAT").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["data"].as_array().unwrap().len(), 1);
    assert_eq!(json["data"][0]["id"], 10);
    assert_eq!(json["pagination"]["total"], 1);

    let (_, json) = get_json(&app, "/prodi?nama=fo").await;
    assert_eq!(json["data"].as_array().unwrap().len(), 1);
    assert_eq!(json["data"][0]["id"], 10);

    let (status, json) = get_json(&app, "/prodi?nama=a%22b").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["data"].as_array().unwrap().len(), 0);
    assert_eq!(json["pagination"]["total"], 0);

    for uri in ["/prodi?nama=%25", "/prodi?nama=_", "/prodi?nama=%5C"] {
        let (status, json) = get_json(&app, uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["pagination"]["total"], 0, "gagal pada {uri}");
        assert_eq!(
            json["data"].as_array().unwrap().len(),
            0,
            "gagal pada {uri}"
        );
    }
}
