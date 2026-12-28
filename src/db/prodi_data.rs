use sqlx::FromRow;

use crate::{db::DbPool, error::AppError};

#[derive(FromRow)]
pub struct ProdiDataRow {
    pub id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub status: String,
    pub sumber: String,
    pub diakses_pada: String,
    pub catatan: Option<String>,
}

#[derive(FromRow)]
pub struct ProdiMetrikRow {
    pub data_id: i64,
    pub metrik: String,
    pub nilai: f64,
}

pub async fn data_by_prodi(db: &DbPool, prodi_id: i64) -> Result<Vec<ProdiDataRow>, AppError> {
    let rows = sqlx::query_as::<_, ProdiDataRow>(
        r#"
        SELECT id, jalur, tahun, status, sumber, diakses_pada, catatan
        FROM prodi_data
        WHERE prodi_id = ?
        ORDER BY jalur ASC, tahun DESC, sumber ASC
        "#,
    )
    .bind(prodi_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_by_prodi(db: &DbPool, prodi_id: i64) -> Result<Vec<ProdiMetrikRow>, AppError> {
    let rows = sqlx::query_as::<_, ProdiMetrikRow>(
        r#"
        SELECT m.data_id, m.metrik, m.nilai
        FROM prodi_data_metrik m
        JOIN prodi_data d ON d.id = m.data_id
        WHERE d.prodi_id = ?
        "#,
    )
    .bind(prodi_id)
    .fetch_all(db)
    .await?;
    Ok(rows)
}
