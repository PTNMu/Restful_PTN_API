use axum::{Router, body::Body, http::Request};
use tower::ServiceExt;

use crate::{app::AppState, db, routes::ptn};

async fn app_dengan_data() -> Router {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A'), (2, 'PTN B')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO prodi (id, ptn_id, nama, jenjang)
         VALUES (10, 1, 'Informatika', 'S1'),
                (11, 2, 'Informatika', 'D4'),
                (12, 2, 'Manajemen', 'S1')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan (id, prodi_id, jalur, tahun, sumber, catatan)
         VALUES (1, 10, 'snbp', 2025, 's1', NULL),
                (2, 10, 'snbp', 2026, 's2', 'catatan'),
                (3, 10, 'snbt', 2026, 's3', NULL)",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai)
         VALUES (1, 'rata_rata_rapor', 80.0),
                (2, 'rata_rata_rapor', 85.0),
                (3, 'skor_total', 700.0)",
    )
    .execute(&pool)
    .await
    .unwrap();

    ptn::router().with_state(AppState { db: pool })
}

async fn get_json(app: &Router, uri: &str) -> (axum::http::StatusCode, serde_json::Value) {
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
async fn prodi_menampilkan_rujukan_terbaru_per_jalur_dan_filter() {
    let app = app_dengan_data().await;
    let (status, json) = get_json(&app, "/1/prodi?jalur=snbt").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let rujukan = &json[0]["rujukan"];
    assert_eq!(rujukan.as_array().unwrap().len(), 1);
    assert_eq!(rujukan[0]["jalur"], "snbt");
    assert_eq!(rujukan[0]["metrik"]["skor_total"], 700.0);

    let (_, json) = get_json(&app, "/1/prodi").await;
    let rujukan = json[0]["rujukan"].as_array().unwrap();
    assert_eq!(rujukan.len(), 2);
    assert_eq!(rujukan[0]["tahun"], 2026);
    assert_eq!(rujukan[0]["metrik"]["rata_rata_rapor"], 85.0);
}

#[tokio::test]
async fn filter_jenjang_dan_pencarian_nama() {
    let app = app_dengan_data().await;

    let (_, json) = get_json(&app, "/2/prodi?jenjang=d4").await;
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["nama"], "Informatika");
    assert_eq!(json[0]["jenjang"], "D4");

    let (_, json) = get_json(&app, "/prodi?nama=INFORMATIKA").await;
    assert_eq!(json.as_array().unwrap().len(), 2);
    assert_eq!(json[0]["ptn_nama"], "PTN A");
    assert_eq!(json[1]["ptn_nama"], "PTN B");

    let (_, json) = get_json(&app, "/prodi?nama=informatika&jenjang=S1").await;
    assert_eq!(json.as_array().unwrap().len(), 1);
    assert_eq!(json[0]["ptn_nama"], "PTN A");

    let (_, json) = get_json(&app, "/prodi").await;
    assert_eq!(json.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn jalur_tidak_valid_ditolak() {
    let app = app_dengan_data().await;
    let (status, _) = get_json(&app, "/1/prodi?jalur=mandiri").await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    let (status, _) = get_json(&app, "/prodi?jalur=mandiri").await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn detail_prodi_menampilkan_semua_rujukan_historis() {
    let app = app_dengan_data().await;
    let (status, json) = get_json(&app, "/1/prodi/10").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(json["nama"], "Informatika");
    assert_eq!(json["ptn_nama"], "PTN A");

    let rujukan = json["rujukan"].as_array().unwrap();
    assert_eq!(rujukan.len(), 3);
    assert_eq!(rujukan[0]["jalur"], "snbp");
    assert_eq!(rujukan[0]["tahun"], 2026);
    assert_eq!(rujukan[1]["tahun"], 2025);
    assert_eq!(rujukan[2]["jalur"], "snbt");
}

#[tokio::test]
async fn detail_prodi_tidak_ditemukan() {
    let app = app_dengan_data().await;
    let (status, _) = get_json(&app, "/1/prodi/999").await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
    let (status, _) = get_json(&app, "/2/prodi/10").await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
}
