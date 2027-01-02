mod validate;
mod validate_data;

use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{db::DbPool, error::AppError, models::seed::SeedData};

pub(crate) use validate::validate_seed;

const MAKS_BACKUP_SEED: usize = 3;

pub async fn load_seed(pool: &DbPool, seed_path: &str) -> Result<(), AppError> {
    let path = Path::new(seed_path);
    if !path.exists() {
        tracing::warn!("file seed tidak ditemukan: {} (dilewati)", seed_path);
        return Ok(());
    }

    let content = fs::read_to_string(path)?;
    let seed: SeedData = serde_json::from_str(&content)
        .map_err(|e| AppError::BadRequest(format!("format seed.json tidak valid: {e}")))?;

    validate_seed(&seed)?;
    let file_backup = backup_sebelum_replace(pool).await?;

    let mut tx = pool.begin().await?;

    // Seed adalah sumber kebenaran penuh untuk seluruh tabel di bawah ini;
    // hapus dulu dalam transaksi yang sama agar entri yang dicabut dari seed tidak tersisa.
    for sql in [
        "DELETE FROM rujukan_metrik",
        "DELETE FROM rujukan",
        "DELETE FROM prodi_data_metrik",
        "DELETE FROM prodi_data",
        "DELETE FROM rumpun_data_metrik",
        "DELETE FROM rumpun_data",
        "DELETE FROM prodi_rumpun",
        "DELETE FROM prodi",
        "DELETE FROM rumpun",
        "DELETE FROM ptn",
        "DELETE FROM sumber_belajar_topik",
        "DELETE FROM sumber_belajar",
    ] {
        sqlx::query(sql).execute(&mut *tx).await?;
    }

    for ptn in &seed.ptn {
        sqlx::query(
            r#"
            INSERT INTO ptn (id, nama)
            VALUES (?, ?)
            ON CONFLICT(id) DO UPDATE SET nama = excluded.nama
            "#,
        )
        .bind(ptn.id)
        .bind(ptn.nama.trim())
        .execute(&mut *tx)
        .await?;
    }

    for prodi in &seed.prodi {
        sqlx::query(
            r#"
            INSERT INTO prodi (id, ptn_id, nama, jenjang)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                ptn_id = excluded.ptn_id,
                nama = excluded.nama,
                jenjang = excluded.jenjang
            "#,
        )
        .bind(prodi.id)
        .bind(prodi.ptn_id)
        .bind(prodi.nama.trim())
        .bind(prodi.jenjang.trim())
        .execute(&mut *tx)
        .await?;
    }

    for rumpun in &seed.rumpun {
        sqlx::query(
            r#"
            INSERT INTO rumpun (id, ptn_id, kode, nama)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                ptn_id = excluded.ptn_id,
                kode = excluded.kode,
                nama = excluded.nama
            "#,
        )
        .bind(rumpun.id)
        .bind(rumpun.ptn_id)
        .bind(rumpun.kode.trim())
        .bind(rumpun.nama.trim())
        .execute(&mut *tx)
        .await?;
    }

    for mapping in &seed.prodi_rumpun {
        sqlx::query(
            r#"
            INSERT INTO prodi_rumpun (prodi_id, rumpun_id)
            VALUES (?, ?)
            ON CONFLICT(prodi_id) DO UPDATE SET rumpun_id = excluded.rumpun_id
            "#,
        )
        .bind(mapping.prodi_id)
        .bind(mapping.rumpun_id)
        .execute(&mut *tx)
        .await?;
    }

    for data in &seed.rumpun_data {
        let catatan = catatan_terisi(data.catatan.as_deref());
        let data_id: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO rumpun_data (rumpun_id, jalur, tahun, status, sumber, diakses_pada, catatan)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(rumpun_id, jalur, tahun, sumber) DO UPDATE SET
                status = excluded.status,
                diakses_pada = excluded.diakses_pada,
                catatan = excluded.catatan
            RETURNING id
            "#,
        )
        .bind(data.rumpun_id)
        .bind(&data.jalur)
        .bind(data.tahun)
        .bind(&data.status)
        .bind(data.sumber.trim())
        .bind(data.diakses_pada.trim())
        .bind(catatan)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM rumpun_data_metrik WHERE data_id = ?")
            .bind(data_id)
            .execute(&mut *tx)
            .await?;
        for (metrik, nilai) in &data.metrik {
            sqlx::query("INSERT INTO rumpun_data_metrik (data_id, metrik, nilai) VALUES (?, ?, ?)")
                .bind(data_id)
                .bind(metrik)
                .bind(nilai)
                .execute(&mut *tx)
                .await?;
        }
    }

    for data in &seed.prodi_data {
        let catatan = catatan_terisi(data.catatan.as_deref());
        let data_id: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO prodi_data (prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(prodi_id, jalur, tahun, sumber) DO UPDATE SET
                status = excluded.status,
                diakses_pada = excluded.diakses_pada,
                catatan = excluded.catatan
            RETURNING id
            "#,
        )
        .bind(data.prodi_id)
        .bind(&data.jalur)
        .bind(data.tahun)
        .bind(&data.status)
        .bind(data.sumber.trim())
        .bind(data.diakses_pada.trim())
        .bind(catatan)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM prodi_data_metrik WHERE data_id = ?")
            .bind(data_id)
            .execute(&mut *tx)
            .await?;
        for (metrik, nilai) in &data.metrik {
            sqlx::query("INSERT INTO prodi_data_metrik (data_id, metrik, nilai) VALUES (?, ?, ?)")
                .bind(data_id)
                .bind(metrik)
                .bind(nilai)
                .execute(&mut *tx)
                .await?;
        }
    }

    for r in &seed.rujukan {
        let catatan = catatan_terisi(r.catatan.as_deref());
        let rujukan_id: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO rujukan (prodi_id, jalur, tahun, status, sumber, diakses_pada, catatan)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(prodi_id, jalur, tahun) DO UPDATE SET
                status = excluded.status,
                sumber = excluded.sumber,
                diakses_pada = excluded.diakses_pada,
                catatan = excluded.catatan
            RETURNING id
            "#,
        )
        .bind(r.prodi_id)
        .bind(&r.jalur)
        .bind(r.tahun)
        .bind(&r.status)
        .bind(r.sumber.trim())
        .bind(r.diakses_pada.trim())
        .bind(catatan)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM rujukan_metrik WHERE rujukan_id = ?")
            .bind(rujukan_id)
            .execute(&mut *tx)
            .await?;
        for (metrik, nilai) in &r.metrik {
            sqlx::query("INSERT INTO rujukan_metrik (rujukan_id, metrik, nilai) VALUES (?, ?, ?)")
                .bind(rujukan_id)
                .bind(metrik)
                .bind(nilai)
                .execute(&mut *tx)
                .await?;
        }
    }

    for s in &seed.sumber_belajar {
        let catatan = catatan_terisi(s.catatan.as_deref());
        let id = s.id.trim();
        sqlx::query(
            r#"
            INSERT INTO sumber_belajar (id, judul, url, penyedia, jenis, bahasa, gratis, catatan, terakhir_dicek)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                judul = excluded.judul,
                url = excluded.url,
                penyedia = excluded.penyedia,
                jenis = excluded.jenis,
                bahasa = excluded.bahasa,
                gratis = excluded.gratis,
                catatan = excluded.catatan,
                terakhir_dicek = excluded.terakhir_dicek
            "#,
        )
        .bind(id)
        .bind(s.judul.trim())
        .bind(s.url.trim())
        .bind(s.penyedia.trim())
        .bind(s.jenis.trim())
        .bind(s.bahasa.trim())
        .bind(if s.gratis { 1_i64 } else { 0_i64 })
        .bind(catatan)
        .bind(s.terakhir_dicek.trim())
        .execute(&mut *tx)
        .await?;

        sqlx::query("DELETE FROM sumber_belajar_topik WHERE sumber_id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for topik in &s.topik {
            sqlx::query("INSERT INTO sumber_belajar_topik (sumber_id, topik) VALUES (?, ?)")
                .bind(id)
                .bind(topik.trim())
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;
    if let Some(file) = file_backup
        && let Err(e) = rotasi_backup(&file, MAKS_BACKUP_SEED)
    {
        tracing::warn!("gagal merotasi backup database: {e}");
    }
    tracing::info!(
        "seed dimuat: {} ptn, {} prodi, {} rumpun, {} data rumpun, {} data prodi, {} rujukan, {} sumber belajar",
        seed.ptn.len(),
        seed.prodi.len(),
        seed.rumpun.len(),
        seed.rumpun_data.len(),
        seed.prodi_data.len(),
        seed.rujukan.len(),
        seed.sumber_belajar.len()
    );

    Ok(())
}

fn catatan_terisi(catatan: Option<&str>) -> Option<&str> {
    catatan.map(str::trim).filter(|s| !s.is_empty())
}

async fn backup_sebelum_replace(pool: &DbPool) -> Result<Option<String>, AppError> {
    let file: String =
        sqlx::query_scalar("SELECT file FROM pragma_database_list WHERE name = 'main'")
            .fetch_one(pool)
            .await?;
    if file.is_empty() || database_kosong(pool).await? {
        return Ok(None);
    }

    let mut stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let mut path = format!("{file}.backup-{stamp}");
    while Path::new(&path).exists() {
        stamp += 1;
        path = format!("{file}.backup-{stamp}");
    }
    sqlx::query("VACUUM INTO ?")
        .bind(&path)
        .execute(pool)
        .await?;
    tracing::info!("backup database sebelum replace seed: {}", path);
    Ok(Some(file))
}

async fn database_kosong(pool: &DbPool) -> Result<bool, AppError> {
    let terisi: i64 = sqlx::query_scalar(
        r#"
        SELECT EXISTS(SELECT 1 FROM ptn)
            OR EXISTS(SELECT 1 FROM prodi)
            OR EXISTS(SELECT 1 FROM rumpun)
            OR EXISTS(SELECT 1 FROM prodi_rumpun)
            OR EXISTS(SELECT 1 FROM rumpun_data)
            OR EXISTS(SELECT 1 FROM prodi_data)
            OR EXISTS(SELECT 1 FROM rujukan)
            OR EXISTS(SELECT 1 FROM sumber_belajar)
        "#,
    )
    .fetch_one(pool)
    .await?;
    Ok(terisi == 0)
}

fn rotasi_backup(file: &str, maks: usize) -> Result<(), AppError> {
    let path = Path::new(file);
    let dir = path.parent().unwrap_or(Path::new("."));
    let prefix = format!(
        "{}.backup-",
        path.file_name().unwrap_or_default().to_string_lossy()
    );
    let mut backups: Vec<_> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
        })
        .collect();
    backups.sort();
    if backups.len() > maks {
        for old in &backups[..backups.len() - maks] {
            fs::remove_file(old)?;
        }
    }
    Ok(())
}
