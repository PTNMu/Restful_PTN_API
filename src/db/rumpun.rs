use sqlx::FromRow;

use crate::{db::DbPool, error::AppError};

#[derive(FromRow)]
pub struct RumpunRow {
    pub id: i64,
    pub kode: String,
    pub nama: String,
}

#[derive(FromRow)]
pub struct ProdiRumpunRow {
    pub id: i64,
    pub nama: String,
    pub jenjang: String,
    pub rumpun_id: i64,
}

#[derive(FromRow)]
pub struct RumpunDataRow {
    pub id: i64,
    pub rumpun_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    pub catatan: Option<String>,
}

#[derive(FromRow)]
pub struct RumpunMetrikRow {
    pub data_id: i64,
    pub metrik: String,
    pub nilai: f64,
}

pub async fn rumpun_by_ptn(db: &DbPool, ptn_id: i64) -> Result<Vec<RumpunRow>, AppError> {
    let rows = sqlx::query_as::<_, RumpunRow>(
        "SELECT id, kode, nama FROM rumpun WHERE ptn_id = ? ORDER BY kode ASC",
    )
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn prodi_rumpun_by_ptn(
    db: &DbPool,
    ptn_id: i64,
) -> Result<Vec<ProdiRumpunRow>, AppError> {
    let rows = sqlx::query_as::<_, ProdiRumpunRow>(
        r#"
        SELECT p.id, p.nama, p.jenjang, pr.rumpun_id
        FROM prodi p
        JOIN prodi_rumpun pr ON pr.prodi_id = p.id
        WHERE p.ptn_id = ?
        ORDER BY p.nama ASC
        "#,
    )
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn rumpun_by_prodi(db: &DbPool, prodi_id: i64) -> Result<Option<RumpunRow>, AppError> {
    let row = sqlx::query_as::<_, RumpunRow>(
        r#"
        SELECT r.id, r.kode, r.nama
        FROM rumpun r
        JOIN prodi_rumpun pr ON pr.rumpun_id = r.id
        WHERE pr.prodi_id = ?
        "#,
    )
    .bind(prodi_id)
    .fetch_optional(db)
    .await?;
    Ok(row)
}

pub async fn rumpun_data_by_ptn(db: &DbPool, ptn_id: i64) -> Result<Vec<RumpunDataRow>, AppError> {
    let rows = sqlx::query_as::<_, RumpunDataRow>(
        r#"
        SELECT d.id, d.rumpun_id, d.jalur, d.tahun, d.status, d.sumber, d.diakses_pada, d.catatan
        FROM rumpun_data d
        JOIN rumpun r ON r.id = d.rumpun_id
        WHERE r.ptn_id = ?
        ORDER BY d.rumpun_id ASC, d.jalur ASC, d.tahun DESC, d.sumber ASC
        "#,
    )
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn rumpun_data_by_rumpun(
    db: &DbPool,
    rumpun_id: i64,
) -> Result<Vec<RumpunDataRow>, AppError> {
    let rows = sqlx::query_as::<_, RumpunDataRow>(
        r#"
        SELECT id, rumpun_id, jalur, tahun, status, sumber, diakses_pada, catatan
        FROM rumpun_data
        WHERE rumpun_id = ?
        ORDER BY jalur ASC, tahun DESC, sumber ASC
        "#,
    )
    .bind(rumpun_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_rumpun_by_ptn(
    db: &DbPool,
    ptn_id: i64,
) -> Result<Vec<RumpunMetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, RumpunMetrikRow>(
        r#"
        SELECT m.data_id, m.metrik, m.nilai
        FROM rumpun_data_metrik m
        JOIN rumpun_data d ON d.id = m.data_id
        JOIN rumpun r ON r.id = d.rumpun_id
        WHERE r.ptn_id = ?
        "#,
    )
    .bind(ptn_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_rumpun_by_rumpun(
    db: &DbPool,
    rumpun_id: i64,
) -> Result<Vec<RumpunMetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, RumpunMetrikRow>(
        r#"
        SELECT m.data_id, m.metrik, m.nilai
        FROM rumpun_data_metrik m
        JOIN rumpun_data d ON d.id = m.data_id
        WHERE d.rumpun_id = ?
        "#,
    )
    .bind(rumpun_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}
