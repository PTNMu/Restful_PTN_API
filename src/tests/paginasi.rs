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
    sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A'), (2, 'PTN B')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO prodi (id, ptn_id, nama, jenjang) VALUES
         (10, 1, 'Akuntansi', 'S1'),
         (11, 1, 'Informatika', 'S1'),
         (12, 1, 'Informatika', 'D4'),
         (20, 2, 'Informatika', 'S1'),
         (21, 2, 'Manajemen', 'S1')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan (id, prodi_id, jalur, tahun, status, sumber, diakses_pada)
         VALUES (1, 10, 'snbt', 2026, 'resmi', 's1', '2026-01-01'),
                (2, 11, 'snbt', 2026, 'estimasi', 's2', '2026-01-02'),
                (3, 20, 'snbt', 2026, 'estimasi', 's3', '2026-01-03')",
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

fn ids(json: &serde_json::Value) -> Vec<i64> {
    json["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn halaman_pertama_berikutnya_dan_batas_akhir() {
    let app = app_dengan_data().await;

    let (status, p1) = get_json(&app, "/prodi?per_page=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ids(&p1), vec![10, 11]);
    assert_eq!(p1["pagination"]["page"], 1);
    assert_eq!(p1["pagination"]["per_page"], 2);
    assert_eq!(p1["pagination"]["total"], 5);
    assert_eq!(p1["pagination"]["total_pages"], 3);
    assert_eq!(p1["pagination"]["has_next"], true);

    let (_, p2) = get_json(&app, "/prodi?per_page=2&page=2").await;
    assert_eq!(ids(&p2), vec![12, 20]);
    assert_eq!(p2["pagination"]["has_next"], true);

    let (_, p3) = get_json(&app, "/prodi?per_page=2&page=3").await;
    assert_eq!(ids(&p3), vec![21]);
    assert_eq!(p3["pagination"]["has_next"], false);

    let (_, lewat) = get_json(&app, "/prodi?per_page=2&page=4").await;
    assert_eq!(ids(&lewat), Vec::<i64>::new());
    assert_eq!(lewat["pagination"]["total"], 5);
    assert_eq!(lewat["pagination"]["has_next"], false);

    let (_, default) = get_json(&app, "/prodi").await;
    assert_eq!(default["pagination"]["per_page"], 20);
    assert_eq!(ids(&default).len(), 5);
}

#[tokio::test]
async fn pagination_hormati_filter_dan_rujukan_per_halaman() {
    let app = app_dengan_data().await;

    let (_, json) = get_json(&app, "/prodi?nama=INFORMATIKA&jenjang=S1&per_page=1").await;
    assert_eq!(ids(&json), vec![11]);
    assert_eq!(json["pagination"]["total"], 2);
    assert_eq!(json["pagination"]["total_pages"], 2);
    assert_eq!(json["pagination"]["has_next"], true);
    assert_eq!(json["data"][0]["rujukan"].as_array().unwrap().len(), 1);

    let (_, json) = get_json(&app, "/prodi?nama=INFORMATIKA&jenjang=S1&per_page=1&page=2").await;
    assert_eq!(ids(&json), vec![20]);
    assert_eq!(json["pagination"]["total"], 2);
    assert_eq!(json["data"][0]["rujukan"].as_array().unwrap().len(), 1);

    let (_, json) = get_json(
        &app,
        "/prodi?nama=INFORMATIKA&jenjang=S1&jalur=snbt&per_page=2",
    )
    .await;
    assert_eq!(ids(&json), vec![11, 20]);
    assert_eq!(json["pagination"]["total"], 2);
    assert_eq!(json["data"][0]["rujukan"][0]["jalur"], "snbt");

    let (_, json) = get_json(&app, "/1/prodi?per_page=2&page=2").await;
    assert_eq!(ids(&json), vec![12]);
    assert_eq!(json["pagination"]["total"], 3);
    assert_eq!(json["pagination"]["total_pages"], 2);
    assert_eq!(json["pagination"]["has_next"], false);
}

#[tokio::test]
async fn parameter_pagination_tidak_valid_ditolak() {
    let app = app_dengan_data().await;

    for uri in [
        "/prodi?page=0",
        "/prodi?per_page=0",
        "/prodi?per_page=101",
        "/1/prodi?page=0",
        "/1/prodi?per_page=101",
    ] {
        let (status, json) = get_json(&app, uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "gagal pada {uri}");
        assert_eq!(json["error"]["code"], "BAD_REQUEST");
    }

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/prodi?page=abc")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
