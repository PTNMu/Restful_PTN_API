use sqlx::FromRow;

use crate::{db::DbPool, error::AppError};

#[derive(FromRow)]
pub struct RujukanRow {
    pub id: i64,
    pub prodi_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    pub catatan: Option<String>,
}

#[derive(FromRow)]
pub struct MetrikRow {
    pub rujukan_id: i64,
    pub metrik: String,
    pub nilai: f64,
}

pub async fn rujukan_prodi(db: &DbPool, prodi_id: i64) -> Result<Vec<RujukanRow>, AppError> {
    let rows = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT id, prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan
        FROM rujukan
        WHERE prodi_id = ?
        ORDER BY jalur ASC, tahun DESC
        "#,
    )
    .bind(prodi_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn rujukan_prodi_terbaru(
    db: &DbPool,
    prodi_id: i64,
    jalur: &str,
) -> Result<Option<RujukanRow>, AppError> {
    let row = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT id, prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan
        FROM rujukan
        WHERE prodi_id = ? AND jalur = ?
        ORDER BY tahun DESC
        LIMIT 1
        "#,
    )
    .bind(prodi_id)
    .bind(jalur)
    .fetch_optional(db)
    .await?;
    Ok(row)
}

pub async fn metrik_rujukan(db: &DbPool, rujukan_id: i64) -> Result<Vec<MetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, MetrikRow>(
        r#"
        SELECT rujukan_id, metrik, nilai
        FROM rujukan_metrik
        WHERE rujukan_id = ?
        ORDER BY metrik ASC
        "#,
    )
    .bind(rujukan_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_prodi(db: &DbPool, prodi_id: i64) -> Result<Vec<MetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, MetrikRow>(
        r#"
        SELECT rm.rujukan_id, rm.metrik, rm.nilai
        FROM rujukan_metrik rm
        JOIN rujukan r ON r.id = rm.rujukan_id
        WHERE r.prodi_id = ?
        "#,
    )
    .bind(prodi_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

// shortcut: global search still fetches latest rujukan broadly; per-PTN lists scope by ptn_id.
pub async fn rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
    ptn_id: Option<i64>,
) -> Result<Vec<RujukanRow>, AppError> {
    let rows = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT r.id, r.prodi_id, r.jalur, r.tahun, r.status, r.sumber, r.diakses_pada, r.catatan
        FROM rujukan r
        WHERE r.tahun = (
              SELECT MAX(r2.tahun) FROM rujukan r2
              WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur
          )
          AND (? IS NULL OR r.jalur = ?)
          AND (? IS NULL OR r.prodi_id IN (SELECT id FROM prodi WHERE ptn_id = ?))
        ORDER BY r.jalur ASC
        "#,
    )
    .bind(jalur)
    .bind(jalur)
    .bind(ptn_id)
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
    ptn_id: Option<i64>,
) -> Result<Vec<MetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, MetrikRow>(
        r#"
        SELECT rm.rujukan_id, rm.metrik, rm.nilai
        FROM rujukan_metrik rm
        JOIN rujukan r ON r.id = rm.rujukan_id
        WHERE r.tahun = (
              SELECT MAX(r2.tahun) FROM rujukan r2
              WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur
          )
          AND (? IS NULL OR r.jalur = ?)
          AND (? IS NULL OR r.prodi_id IN (SELECT id FROM prodi WHERE ptn_id = ?))
        "#,
    )
    .bind(jalur)
    .bind(jalur)
    .bind(ptn_id)
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}
