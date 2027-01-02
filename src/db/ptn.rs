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

fn like_query(nama: &str) -> String {
    nama.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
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
            "SELECT id, nama FROM ptn WHERE lower(nama) LIKE '%' || lower(?) || '%' ESCAPE '\\' ORDER BY id ASC",
        )
        .bind(like_query(nama))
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

pub async fn cari_prodi(
    db: &DbPool,
    nama: &str,
    jenjang: &str,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ProdiRow>, i64), AppError> {
    let (rows, total) = if nama.is_empty() {
        let rows = sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            WHERE (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC, p.id ASC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(jenjang)
        .bind(jenjang)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await?;
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM prodi p WHERE (? = '' OR upper(p.jenjang) = upper(?))",
        )
        .bind(jenjang)
        .bind(jenjang)
        .fetch_one(db)
        .await?;
        (rows, total)
    } else if nama.chars().count() >= 3 {
        let fts = fts_query(nama);
        let rows = sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            JOIN prodi_fts ON prodi_fts.rowid = p.id
            WHERE prodi_fts MATCH ?
              AND (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC, p.id ASC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(&fts)
        .bind(jenjang)
        .bind(jenjang)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await?;
        let total = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*)
            FROM prodi p
            JOIN prodi_fts ON prodi_fts.rowid = p.id
            WHERE prodi_fts MATCH ?
              AND (? = '' OR upper(p.jenjang) = upper(?))
            "#,
        )
        .bind(&fts)
        .bind(jenjang)
        .bind(jenjang)
        .fetch_one(db)
        .await?;
        (rows, total)
    } else {
        let rows = sqlx::query_as::<_, ProdiRow>(
            r#"
            SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
            FROM prodi p
            JOIN ptn pt ON pt.id = p.ptn_id
            WHERE lower(p.nama) LIKE '%' || lower(?) || '%' ESCAPE '\'
              AND (? = '' OR upper(p.jenjang) = upper(?))
            ORDER BY pt.nama ASC, p.nama ASC, p.id ASC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(like_query(nama))
        .bind(jenjang)
        .bind(jenjang)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await?;
        let total = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*)
            FROM prodi p
            WHERE lower(p.nama) LIKE '%' || lower(?) || '%' ESCAPE '\'
              AND (? = '' OR upper(p.jenjang) = upper(?))
            "#,
        )
        .bind(like_query(nama))
        .bind(jenjang)
        .bind(jenjang)
        .fetch_one(db)
        .await?;
        (rows, total)
    };
    Ok((rows, total))
}

pub async fn prodi_by_ptn(
    db: &DbPool,
    ptn_id: i64,
    jenjang: &str,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ProdiRow>, i64), AppError> {
    let rows = sqlx::query_as::<_, ProdiRow>(
        r#"
        SELECT p.id, p.ptn_id, pt.nama AS ptn_nama, p.nama, p.jenjang
        FROM prodi p
        JOIN ptn pt ON pt.id = p.ptn_id
        WHERE p.ptn_id = ?
          AND (? = '' OR upper(p.jenjang) = upper(?))
        ORDER BY p.nama ASC, p.id ASC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(ptn_id)
    .bind(jenjang)
    .bind(jenjang)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await?;
    let total = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM prodi p
        WHERE p.ptn_id = ?
          AND (? = '' OR upper(p.jenjang) = upper(?))
        "#,
    )
    .bind(ptn_id)
    .bind(jenjang)
    .bind(jenjang)
    .fetch_one(db)
    .await?;
    Ok((rows, total))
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
