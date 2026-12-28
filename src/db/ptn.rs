use sqlx::FromRow;

use crate::{db::DbPool, error::AppError, models::ptn::Ptn};

#[derive(FromRow)]
pub struct ProdiRow {
    pub id: i64,
    pub ptn_id: i64,
    pub ptn_nama: String,
    pub nama: String,
    pub jenjang: String,
}

#[derive(FromRow)]
pub struct RujukanRow {
    pub id: i64,
    pub prodi_id: i64,
    pub jalur: String,
    pub tahun: i64,
    pub sumber: String,
    pub catatan: Option<String>,
}

#[derive(FromRow)]
pub struct MetrikRow {
    pub rujukan_id: i64,
    pub metrik: String,
    pub nilai: f64,
}

pub async fn list_ptn(db: &DbPool) -> Result<Vec<Ptn>, AppError> {
    let rows = sqlx::query_as::<_, Ptn>("SELECT id, nama FROM ptn ORDER BY nama ASC")
        .fetch_all(db)
        .await?;
    Ok(rows)
}

pub async fn ptn_ada(db: &DbPool, id: i64) -> Result<bool, AppError> {
    let found = sqlx::query_scalar::<_, i64>("SELECT id FROM ptn WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?;
    Ok(found.is_some())
}

pub async fn cari_prodi(db: &DbPool, nama: &str, jenjang: &str) -> Result<Vec<ProdiRow>, AppError> {
    let rows = sqlx::query_as::<_, ProdiRow>(
        r#"
        SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
        FROM prodi p
        JOIN ptn pt ON pt.id = p.ptn_id
        WHERE (? = '' OR lower(p.nama) LIKE '%' || lower(?) || '%')
          AND (? = '' OR upper(p.jenjang) = upper(?))
        ORDER BY pt.nama ASC, p.nama ASC
        "#,
    )
    .bind(nama)
    .bind(nama)
    .bind(jenjang)
    .bind(jenjang)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn prodi_by_ptn(
    db: &DbPool,
    ptn_id: i64,
    jenjang: &str,
) -> Result<Vec<ProdiRow>, AppError> {
    let rows = sqlx::query_as::<_, ProdiRow>(
        r#"
        SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
        FROM prodi p
        JOIN ptn pt ON pt.id = p.ptn_id
        WHERE p.ptn_id = ?
          AND (? = '' OR upper(p.jenjang) = upper(?))
        ORDER BY p.nama ASC
        "#,
    )
    .bind(ptn_id)
    .bind(jenjang)
    .bind(jenjang)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn detail_prodi(
    db: &DbPool,
    ptn_id: i64,
    prodi_id: i64,
) -> Result<Option<ProdiRow>, AppError> {
    let row = sqlx::query_as::<_, ProdiRow>(
        r#"
        SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
        FROM prodi p
        JOIN ptn pt ON pt.id = p.ptn_id
        WHERE p.id = ? AND p.ptn_id = ?
        "#,
    )
    .bind(prodi_id)
    .bind(ptn_id)
    .fetch_optional(db)
    .await?;
    Ok(row)
}

pub async fn rujukan_prodi(db: &DbPool, prodi_id: i64) -> Result<Vec<RujukanRow>, AppError> {
    let rows = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT id, prodi_id, jalur, tahun, sumber, catatan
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

// shortcut: query latest rujukan for all prodi, filter per prodi in memory; narrow with IN() when rujukan grows.
pub async fn rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
) -> Result<Vec<RujukanRow>, AppError> {
    let rows = sqlx::query_as::<_, RujukanRow>(
        r#"
        SELECT r.id, r.prodi_id, r.jalur, r.tahun, r.sumber, r.catatan
        FROM rujukan r
        WHERE r.tahun = (
              SELECT MAX(r2.tahun) FROM rujukan r2
              WHERE r2.prodi_id = r.prodi_id AND r2.jalur = r.jalur
          )
          AND (? IS NULL OR r.jalur = ?)
        ORDER BY r.jalur ASC
        "#,
    )
    .bind(jalur)
    .bind(jalur)
    .fetch_all(db)
    .await?;
    Ok(rows)
}

pub async fn metrik_rujukan_terbaru(
    db: &DbPool,
    jalur: Option<&str>,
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
        "#,
    )
    .bind(jalur)
    .bind(jalur)
    .fetch_all(db)
    .await?;
    Ok(rows)
}
