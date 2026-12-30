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

fn fts_query(nama: &str) -> String {
    format!("\"{}\"", nama.replace('"', "\"\""))
}

pub async fn list_ptn(db: &DbPool, nama: &str) -> Result<Vec<Ptn>, AppError> {
    let rows = if nama.is_empty() {
        sqlx::query_as::<_, Ptn>("SELECT id, nama FROM ptn ORDER BY id ASC")
            .fetch_all(db)
            .await?
    } else if nama.chars().count() >= 3 {
        sqlx::query_as::<_, Ptn>(
            r#"
            SELECT ptn.id, ptn.nama
            FROM ptn
            JOIN ptn_fts ON ptn_fts.rowid = ptn.id
            WHERE ptn_fts MATCH ?
            ORDER BY ptn.id ASC
            "#,
        )
        .bind(fts_query(nama))
        .fetch_all(db)
        .await?
    } else {
        sqlx::query_as::<_, Ptn>(
            "SELECT id, nama FROM ptn WHERE lower(nama) LIKE '%' || lower(?) || '%' ORDER BY id ASC",
        )
        .bind(nama)
        .fetch_all(db)
        .await?
    };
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
    let rows = if nama.is_empty() {
        sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            WHERE (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC
            "#,
        )
        .bind(jenjang)
        .bind(jenjang)
        .fetch_all(db)
        .await?
    } else if nama.chars().count() >= 3 {
        sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            JOIN prodi_fts ON prodi_fts.rowid = p.id
            WHERE prodi_fts MATCH ?
              AND (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC
            "#,
        )
        .bind(fts_query(nama))
        .bind(jenjang)
        .bind(jenjang)
        .fetch_all(db)
        .await?
    } else {
        sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            WHERE lower(p.nama) LIKE '%' || lower(?) || '%'
              AND (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC
            "#,
        )
        .bind(nama)
        .bind(jenjang)
        .bind(jenjang)
        .fetch_all(db)
        .await?
    };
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
