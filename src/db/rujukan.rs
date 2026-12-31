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

fn tambah_filter_prodi<'a>(
    query: &mut sqlx::QueryBuilder<sqlx::Sqlite>,
    jalur: Option<&'a str>,
    prodi_ids: &'a [i64],
) {
    query
        .push(" WHERE r.tahun = (SELECT MAX(r2.tahun) FROM rujukan r2")
        .push(" WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur)")
        .push(" AND (")
        .push_bind(jalur)
        .push(" IS NULL OR r.jalur = ")
        .push_bind(jalur)
        .push(")")
        .push(" AND r.prodi_id IN (");
    let mut sep = query.separated(", ");
    for id in prodi_ids {
        sep.push_bind(*id);
    }
    query.push(")");
}

pub async fn rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
    prodi_ids: &[i64],
) -> Result<Vec<RujukanRow>, AppError> {
    if prodi_ids.is_empty() {
        return Ok(vec![]);
    }

    let mut query = sqlx::QueryBuilder::new(
        "SELECT r.id, r.prodi_id, r.jalur, r.tahun, r.status, r.sumber, r.diakses_pada, r.catatan FROM rujukan r",
    );
    tambah_filter_prodi(&mut query, jalur, prodi_ids);
    query.push(" ORDER BY r.jalur ASC");
    Ok(query.build_query_as::<RujukanRow>().fetch_all(db).await?)
}

pub async fn metrik_rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
    prodi_ids: &[i64],
) -> Result<Vec<MetrikRow>, AppError> {
    if prodi_ids.is_empty() {
        return Ok(vec![]);
    }

    let mut query = sqlx::QueryBuilder::new(
        "SELECT rm.rujukan_id, rm.metrik, rm.nilai FROM rujukan_metrik rm JOIN rujukan r ON r.id = rm.rujukan_id",
    );
    tambah_filter_prodi(&mut query, jalur, prodi_ids);
    Ok(query.build_query_as::<MetrikRow>().fetch_all(db).await?)
}
