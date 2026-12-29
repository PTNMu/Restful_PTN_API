use sqlx::FromRow;

use crate::{db::DbPool, error::AppError};

#[derive(FromRow)]
pub struct SumberBelajarRow {
    pub id: String,
    pub judul: String,
    pub url: String,
    pub penyedia: String,
    pub jenis: String,
    pub terakhir_dicek: String,
}

pub async fn by_topik(
    db: &DbPool,
    topik: &str,
    limit: i64,
) -> Result<Vec<SumberBelajarRow>, AppError> {
    let rows = sqlx::query_as::<_, SumberBelajarRow>(
        r#"
        SELECT sb.id, sb.judul, sb.url, sb.penyedia, sb.jenis, sb.terakhir_dicek
        FROM sumber_belajar sb
        JOIN sumber_belajar_topik t ON t.sumber_id = sb.id
        WHERE t.topik = ?
        ORDER BY sb.id ASC
        LIMIT ?
        "#,
    )
    .bind(topik)
    .bind(limit)
    .fetch_all(db)
    .await?;
    Ok(rows)
}
