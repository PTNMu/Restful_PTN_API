use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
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
         VALUES (10, 1, 'Informatika', 'S1'), (11, 1, 'Manajemen', 'S1'), (12, 2, 'Hukum', 'S1')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan (id, prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan)
         VALUES (1, 10, 'snbp', 2025, 'resmi', 's1', '2026-01-01', NULL),
                (2, 10, 'snbp', 2026, 'resmi', 's2', '2026-01-02', 'rujukan resmi'),
                (3, 10, 'snbt', 2026, 'estimasi', 's3', '2026-01-03', NULL)",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai)
         VALUES (1, 'rata_rata_rapor', 80.0),
                (2, 'rata_rata_rapor', 86.0),
                (3, 'skor_total', 700.0),
                (3, 'penalaran_matematika', 600.0),
                (3, 'literasi_bahasa_inggris', 650.0),
                (3, 'pu', 650.0)",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO sumber_belajar
         (id, judul, url, penyedia, jenis, bahasa, gratis, catatan, terakhir_dicek)
         VALUES
         ('kelasgratis-penalaran-matematika', 'Materi PM', 'https://contoh/pm', 'KelasGratis', 'modul', 'id', 1, NULL, '2026-12-29'),
         ('khan-academy-matematika', 'Khan Math', 'https://contoh/math', 'Khan Academy', 'latihan', 'id', 1, NULL, '2026-12-29'),
         ('rumah-pendidikan-ruang-murid', 'Ruang Murid', 'https://contoh/ruang', 'Kemendikdasmen', 'platform', 'id', 1, NULL, '2026-12-29'),
         ('kelasgratis-tps', 'Materi TPS', 'https://contoh/tps', 'KelasGratis', 'modul', 'id', 1, NULL, '2026-12-29'),
         ('kelasgratis-literasi', 'Materi Literasi', 'https://contoh/literasi', 'KelasGratis', 'modul', 'id', 1, NULL, '2026-12-29')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sumber_belajar_topik (sumber_id, topik)
         VALUES
         ('kelasgratis-penalaran-matematika', 'penalaran_matematika'),
         ('khan-academy-matematika', 'penalaran_matematika'),
         ('khan-academy-matematika', 'pk'),
         ('rumah-pendidikan-ruang-murid', 'literasi_bahasa_indonesia'),
         ('kelasgratis-tps', 'pu'),
         ('kelasgratis-tps', 'pk'),
         ('kelasgratis-literasi', 'literasi_bahasa_inggris')",
    )
    .execute(&pool)
    .await
    .unwrap();

    ptn::router().with_state(AppState { db: pool })
}

async fn post_raw(app: &Router, uri: &str, body: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

async fn post_json(app: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
    post_raw(app, uri, &body.to_string()).await
}

#[tokio::test]
async fn snbp_hanya_membandingkan_tanpa_saran_belajar() {
    let app = app_dengan_data().await;
    let (status, json) = post_json(
        &app,
        "/1/prodi/10/bandingkan",
        json!({"jalur": "snbp", "rata_rata_rapor": 82.5}),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status_referensi"], "tersedia");
    assert_eq!(json["referensi"]["tahun"], 2026);
    assert_eq!(json["referensi"]["metrik"]["rata_rata_rapor"], 86.0);
    assert_eq!(json["posisi"], "di_bawah");
    assert_eq!(json["selisih"], -3.5);
    assert_eq!(json["fokus"].as_array().unwrap().len(), 0);
    assert_eq!(json["nilai_user"]["rata_rata_rapor"], 82.5);
    assert_eq!(json["nilai_user"].get("nilai_mapel"), None);
    let catatan = json["catatan"].as_str().unwrap();
    assert!(catatan.contains("tidak memiliki tes tulis"));
    assert!(catatan.contains("SNBT"));
}

#[tokio::test]
async fn snbp_di_atas_tanpa_fokus() {
    let app = app_dengan_data().await;
    let (status, json) = post_json(
        &app,
        "/1/prodi/10/bandingkan",
        json!({"jalur": "snbp", "rata_rata_rapor": 90}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["posisi"], "di_atas");
    assert_eq!(json["selisih"], 4.0);
    assert_eq!(json["fokus"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn snbt_mengurutkan_gap_subtes_dan_mengabaikan_skor_total() {
    let app = app_dengan_data().await;
    let (status, json) = post_json(
        &app,
        "/1/prodi/10/bandingkan",
        json!({
            "jalur": "snbt",
            "skor": {
                "skor_total": 580,
                "penalaran_matematika": 510,
                "literasi_bahasa_inggris": 620,
                "pu": 600,
                "ppu": 700
            }
        }),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status_referensi"], "tersedia");
    assert_eq!(json["referensi"]["status"], "estimasi");
    assert_eq!(json["posisi"], "di_bawah");
    assert_eq!(json["selisih"], -120.0);
    let fokus = json["fokus"].as_array().unwrap();
    assert_eq!(fokus.len(), 3);
    assert_eq!(fokus[0]["kode"], "penalaran_matematika");
    assert_eq!(fokus[0]["topik"], "Penalaran Matematika");
    assert_eq!(fokus[0]["nilai_referensi"], 600.0);
    assert_eq!(fokus[0]["selisih"], -90.0);
    assert_eq!(fokus[0]["sumber_belajar"].as_array().unwrap().len(), 2);
    assert_eq!(fokus[1]["kode"], "pu");
    assert_eq!(fokus[1]["selisih"], -50.0);
    assert_eq!(fokus[2]["kode"], "literasi_bahasa_inggris");
    assert!(fokus.iter().all(|f| f["kode"] != "skor_total"));
    assert!(fokus.iter().all(|f| f["kode"] != "ppu"));
}

#[tokio::test]
async fn snbt_tanpa_skor_total_subtes_tetap_bisa_difokus() {
    let app = app_dengan_data().await;
    let (status, json) = post_json(
        &app,
        "/1/prodi/10/bandingkan",
        json!({"jalur": "snbt", "skor": {"penalaran_matematika": 550}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["posisi"], Value::Null);
    assert_eq!(json["selisih"], Value::Null);
    let fokus = json["fokus"].as_array().unwrap();
    assert_eq!(fokus.len(), 1);
    assert_eq!(fokus[0]["selisih"], -50.0);
}

#[tokio::test]
async fn referensi_kosong_dan_prodi_tidak_valid() {
    let app = app_dengan_data().await;
    let (status, json) = post_json(
        &app,
        "/1/prodi/11/bandingkan",
        json!({"jalur": "snbp", "rata_rata_rapor": 80}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status_referensi"], "belum_tersedia");
    assert_eq!(json["referensi"], Value::Null);
    assert_eq!(json["posisi"], Value::Null);
    assert_eq!(json["fokus"].as_array().unwrap().len(), 0);
    assert!(json["catatan"].as_str().unwrap().contains("belum tersedia"));

    let (status, _) = post_json(
        &app,
        "/2/prodi/10/bandingkan",
        json!({"jalur": "snbp", "rata_rata_rapor": 80}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn request_tidak_valid_ditolak_400() {
    let app = app_dengan_data().await;
    let kasus = [
        json!({"jalur": "mandiri", "rata_rata_rapor": 80}),
        json!({"jalur": "snbp"}),
        json!({"jalur": "snbp", "rata_rata_rapor": 80, "skor": {"pu": 500}}),
        json!({
            "jalur": "snbp",
            "rata_rata_rapor": 80,
            "nilai_mapel": [{"nama": "Matematika", "nilai": 70}]
        }),
        json!({"jalur": "snbp", "rata_rata_rapor": 101}),
        json!({"jalur": "snbt", "skor": {}}),
        json!({"jalur": "snbt", "skor": {"metrik_asing": 500}}),
        json!({"jalur": "snbt", "rata_rata_rapor": 80, "skor": {"pu": 500}}),
        json!({"jalur": "snbp", "rata_rata_rapor": 80, "field_asing": true}),
    ];
    for body in kasus {
        let (status, json) = post_json(&app, "/1/prodi/10/bandingkan", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "body: {json}");
        assert_eq!(json["error"]["code"], "BAD_REQUEST");
    }

    let (status, json) = post_raw(&app, "/1/prodi/10/bandingkan", "{bukan json").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
}
