use crate::db::{self, rujukan};

async fn pool_dengan_dua_ptn() -> db::DbPool {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    sqlx::query("INSERT INTO ptn (id, nama) VALUES (1, 'PTN A'), (2, 'PTN B')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO prodi (id, ptn_id, nama, jenjang)
         VALUES (10, 1, 'Informatika', 'S1'),
                (11, 1, 'Manajemen', 'S1'),
                (20, 2, 'Hukum', 'S1')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan (id, prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan)
         VALUES (1, 10, 'snbt', 2025, 'resmi', 's1', '2026-01-01', NULL),
                (2, 10, 'snbt', 2026, 'resmi', 's2', '2026-01-02', NULL),
                (3, 11, 'snbt', 2026, 'estimasi', 's3', '2026-01-03', NULL),
                (4, 20, 'snbt', 2026, 'estimasi', 's4', '2026-01-04', NULL)",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai)
         VALUES (1, 'skor_total', 650),
                (2, 'skor_total', 700),
                (3, 'skor_total', 600),
                (4, 'skor_total', 800)",
    )
    .execute(&pool)
    .await
    .unwrap();
    pool
}

#[tokio::test]
async fn rujukan_terbaru_hanya_mengambil_prodi_diminta() {
    let pool = pool_dengan_dua_ptn().await;

    let rows = rujukan::rujukan_terbaru(&pool, Some("snbt"), &[10, 11])
        .await
        .unwrap();
    let ids: Vec<i64> = rows.iter().map(|r| r.id).collect();
    assert_eq!(ids, vec![2, 3]);

    let metrik = rujukan::metrik_rujukan_terbaru(&pool, Some("snbt"), &[10, 11])
        .await
        .unwrap();
    let rujukan_ids: Vec<i64> = metrik.iter().map(|m| m.rujukan_id).collect();
    assert_eq!(rujukan_ids, vec![2, 3]);

    let satu = rujukan::rujukan_terbaru(&pool, Some("snbt"), &[10])
        .await
        .unwrap();
    assert_eq!(satu.len(), 1);
    assert_eq!(satu[0].id, 2);

    let semua = rujukan::rujukan_terbaru(&pool, Some("snbt"), &[10, 11, 20])
        .await
        .unwrap();
    assert_eq!(semua.len(), 3);
}
