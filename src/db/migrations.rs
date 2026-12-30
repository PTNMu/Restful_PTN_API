use crate::{db::DbPool, error::AppError};

pub async fn run_migrations(pool: &DbPool) -> Result<(), AppError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ptn (
            id INTEGER PRIMARY KEY,
            nama TEXT NOT NULL UNIQUE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS prodi (
            id INTEGER PRIMARY KEY,
            ptn_id INTEGER NOT NULL,
            nama TEXT NOT NULL,
            jenjang TEXT NOT NULL,
            FOREIGN KEY (ptn_id) REFERENCES ptn(id) ON DELETE CASCADE,
            UNIQUE (ptn_id, nama, jenjang)
        );
        "#,
    )
    .execute(pool)
    .await?;

    let pencarian_sql = [
        "CREATE INDEX IF NOT EXISTS idx_prodi_jenjang ON prodi(jenjang)",
        "CREATE VIRTUAL TABLE IF NOT EXISTS ptn_fts USING fts5(nama, content='ptn', content_rowid='id', tokenize='trigram')",
        "CREATE VIRTUAL TABLE IF NOT EXISTS prodi_fts USING fts5(nama, content='prodi', content_rowid='id', tokenize='trigram')",
        "CREATE TRIGGER IF NOT EXISTS ptn_fts_ai AFTER INSERT ON ptn BEGIN INSERT INTO ptn_fts(rowid, nama) VALUES (new.id, new.nama); END",
        "CREATE TRIGGER IF NOT EXISTS ptn_fts_ad AFTER DELETE ON ptn BEGIN INSERT INTO ptn_fts(ptn_fts, rowid, nama) VALUES ('delete', old.id, old.nama); END",
        "CREATE TRIGGER IF NOT EXISTS ptn_fts_au AFTER UPDATE ON ptn BEGIN INSERT INTO ptn_fts(ptn_fts, rowid, nama) VALUES ('delete', old.id, old.nama); INSERT INTO ptn_fts(rowid, nama) VALUES (new.id, new.nama); END",
        "CREATE TRIGGER IF NOT EXISTS prodi_fts_ai AFTER INSERT ON prodi BEGIN INSERT INTO prodi_fts(rowid, nama) VALUES (new.id, new.nama); END",
        "CREATE TRIGGER IF NOT EXISTS prodi_fts_ad AFTER DELETE ON prodi BEGIN INSERT INTO prodi_fts(prodi_fts, rowid, nama) VALUES ('delete', old.id, old.nama); END",
        "CREATE TRIGGER IF NOT EXISTS prodi_fts_au AFTER UPDATE ON prodi BEGIN INSERT INTO prodi_fts(prodi_fts, rowid, nama) VALUES ('delete', old.id, old.nama); INSERT INTO prodi_fts(rowid, nama) VALUES (new.id, new.nama); END",
        "INSERT INTO ptn_fts(ptn_fts) VALUES ('rebuild')",
        "INSERT INTO prodi_fts(prodi_fts) VALUES ('rebuild')",
    ];
    for sql in pencarian_sql {
        sqlx::query(sql).execute(pool).await?;
    }

    // Skema rujukan lama tanpa provenance dibuang; rujukan selalu dimuat ulang dari seed.json.
    let rujukan_ada: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'rujukan'",
    )
    .fetch_one(pool)
    .await?;
    if rujukan_ada > 0 {
        let ada_provenance: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info('rujukan') WHERE name = 'status'",
        )
        .fetch_one(pool)
        .await?;
        if ada_provenance == 0 {
            sqlx::query("DROP TABLE IF EXISTS rujukan_metrik")
                .execute(pool)
                .await?;
            sqlx::query("DROP TABLE IF EXISTS rujukan")
                .execute(pool)
                .await?;
        }
    }

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rumpun (
            id INTEGER PRIMARY KEY,
            ptn_id INTEGER NOT NULL,
            kode TEXT NOT NULL,
            nama TEXT NOT NULL,
            FOREIGN KEY (ptn_id) REFERENCES ptn(id) ON DELETE CASCADE,
            UNIQUE (ptn_id, kode)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS prodi_rumpun (
            prodi_id INTEGER PRIMARY KEY,
            rumpun_id INTEGER NOT NULL,
            FOREIGN KEY (prodi_id) REFERENCES prodi(id) ON DELETE CASCADE,
            FOREIGN KEY (rumpun_id) REFERENCES rumpun(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rumpun_data (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            rumpun_id INTEGER NOT NULL,
            jalur TEXT NOT NULL CHECK (jalur IN ('snbp', 'snbt')),
            tahun INTEGER NOT NULL,
            status TEXT NOT NULL CHECK (status IN ('resmi', 'estimasi')),
            sumber TEXT NOT NULL,
            diakses_pada TEXT NOT NULL,
            catatan TEXT,
            FOREIGN KEY (rumpun_id) REFERENCES rumpun(id) ON DELETE CASCADE,
            UNIQUE (rumpun_id, jalur, tahun, sumber)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rumpun_data_metrik (
            data_id INTEGER NOT NULL,
            metrik TEXT NOT NULL,
            nilai REAL NOT NULL,
            PRIMARY KEY (data_id, metrik),
            FOREIGN KEY (data_id) REFERENCES rumpun_data(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS prodi_data (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            prodi_id INTEGER NOT NULL,
            jalur TEXT NOT NULL CHECK (jalur IN ('snbp', 'snbt')),
            tahun INTEGER NOT NULL,
            status TEXT NOT NULL CHECK (status IN ('resmi', 'estimasi')),
            sumber TEXT NOT NULL,
            diakses_pada TEXT NOT NULL,
            catatan TEXT,
            FOREIGN KEY (prodi_id) REFERENCES prodi(id) ON DELETE CASCADE,
            UNIQUE (prodi_id, jalur, tahun, sumber)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS prodi_data_metrik (
            data_id INTEGER NOT NULL,
            metrik TEXT NOT NULL,
            nilai REAL NOT NULL,
            PRIMARY KEY (data_id, metrik),
            FOREIGN KEY (data_id) REFERENCES prodi_data(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rujukan (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            prodi_id INTEGER NOT NULL,
            jalur TEXT NOT NULL CHECK (jalur IN ('snbp', 'snbt')),
            tahun INTEGER NOT NULL,
            status TEXT NOT NULL CHECK (status IN ('resmi', 'estimasi')),
            sumber TEXT NOT NULL,
            diakses_pada TEXT NOT NULL,
            catatan TEXT,
            FOREIGN KEY (prodi_id) REFERENCES prodi(id) ON DELETE CASCADE,
            UNIQUE (prodi_id, jalur, tahun)
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS rujukan_metrik (
            rujukan_id INTEGER NOT NULL,
            metrik TEXT NOT NULL,
            nilai REAL NOT NULL,
            PRIMARY KEY (rujukan_id, metrik),
            FOREIGN KEY (rujukan_id) REFERENCES rujukan(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS sumber_belajar (
            id TEXT PRIMARY KEY,
            judul TEXT NOT NULL,
            url TEXT NOT NULL,
            penyedia TEXT NOT NULL,
            jenis TEXT NOT NULL,
            bahasa TEXT NOT NULL,
            gratis INTEGER NOT NULL CHECK (gratis IN (0, 1)),
            catatan TEXT,
            terakhir_dicek TEXT NOT NULL
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS sumber_belajar_topik (
            sumber_id TEXT NOT NULL,
            topik TEXT NOT NULL,
            PRIMARY KEY (sumber_id, topik),
            FOREIGN KEY (sumber_id) REFERENCES sumber_belajar(id) ON DELETE CASCADE
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_sumber_belajar_topik_topik ON sumber_belajar_topik(topik)",
    )
    .execute(pool)
    .await?;

    Ok(())
}
