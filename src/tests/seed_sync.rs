use std::fs;

use serde_json::{Value, json};

use crate::db::{self, DbPool, load_seed};

fn seed_kosong() -> Value {
    json!({})
}

fn seed_lengkap() -> Value {
    json!({
      "ptn": [
        { "id": 1, "nama": "PTN A" },
        { "id": 2, "nama": "PTN B" }
      ],
      "prodi": [
        { "id": 10, "ptn_id": 1, "nama": "Informatika", "jenjang": "S1" },
        { "id": 20, "ptn_id": 2, "nama": "Hukum", "jenjang": "S1" }
      ],
      "rumpun": [
        { "id": 100, "ptn_id": 1, "kode": "FMIPA-M", "nama": "FMIPA Matematika" }
      ],
      "prodi_rumpun": [{ "prodi_id": 10, "rumpun_id": 100 }],
      "rumpun_data": [{
        "rumpun_id": 100, "jalur": "snbt", "tahun": 2026, "status": "resmi",
        "sumber": "https://contoh/rumpun", "diakses_pada": "2026-12-28",
        "metrik": { "daya_tampung": 46 }
      }],
      "prodi_data": [{
        "prodi_id": 10, "jalur": "snbp", "tahun": 2026, "status": "resmi",
        "sumber": "https://contoh/prodi", "diakses_pada": "2026-12-28",
        "metrik": { "daya_tampung": 30, "persentase_keketetan": 5.5 }
      }],
      "rujukan": [{
        "prodi_id": 10, "jalur": "snbt", "tahun": 2026, "status": "estimasi",
        "sumber": "https://contoh/rujukan", "diakses_pada": "2026-12-28",
        "catatan": "Estimasi pihak ketiga",
        "metrik": { "skor_total": 650 }
      }],
      "sumber_belajar": [
        sumber("a", ["penalaran_matematika"]),
        sumber("b", ["literasi_bahasa_indonesia"])
      ]
    })
}

fn sumber(id: &str, topik: [&str; 1]) -> Value {
    json!({
      "id": id, "topik": topik, "judul": "Contoh", "url": "https://contoh.id/materi",
      "penyedia": "Penyedia", "jenis": "modul", "bahasa": "id", "gratis": true,
      "terakhir_dicek": "2026-12-29"
    })
}

fn tulis_seed(label: &str, seed: &Value) -> String {
    let path = std::env::temp_dir().join(format!(
        "ptn_rest_api_seed_sync_{}_{label}.json",
        std::process::id()
    ));
    fs::write(&path, serde_json::to_string(seed).unwrap()).unwrap();
    path.to_string_lossy().into_owned()
}

async fn hitung(pool: &DbPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn setup_pool() -> DbPool {
    let pool = db::init_pool("sqlite::memory:").await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn entri_yang_dihapus_dari_seed_tidak_muncul_lagi() {
    let pool = setup_pool().await;
    let awal = json!({
      "ptn": [{ "id": 1, "nama": "PTN A" }],
      "prodi": [{ "id": 10, "ptn_id": 1, "nama": "Informatika", "jenjang": "S1" }]
    });
    let path_awal = tulis_seed("awal", &awal);
    load_seed(&pool, &path_awal).await.unwrap();
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 1);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi").await, 1);

    let path_kosong = tulis_seed("kosong", &seed_kosong());
    assert!(load_seed(&pool, &path_kosong).await.is_err());
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 1);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi").await, 1);

    let tanpa_prodi = json!({
      "ptn": [{ "id": 1, "nama": "PTN A" }]
    });
    let path_tanpa_prodi = tulis_seed("tanpa_prodi", &tanpa_prodi);
    load_seed(&pool, &path_tanpa_prodi).await.unwrap();
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 1);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi").await, 0);

    let _ = fs::remove_file(path_awal);
    let _ = fs::remove_file(path_kosong);
    let _ = fs::remove_file(path_tanpa_prodi);
}

#[tokio::test]
async fn seed_diperbarui_tidak_meninggalkan_relasi_atau_metrik_yatim() {
    let pool = setup_pool().await;
    let path_awal = tulis_seed("lengkap_awal", &seed_lengkap());
    load_seed(&pool, &path_awal).await.unwrap();

    let mut baru = seed_lengkap();
    baru["ptn"][0]["nama"] = json!("PTN A revised");
    baru["ptn"].as_array_mut().unwrap().pop();
    baru["prodi"].as_array_mut().unwrap().pop();
    baru["prodi_rumpun"] = json!([]);
    baru["rujukan"] = json!([]);
    baru["prodi_data"][0]["metrik"]
        .as_object_mut()
        .unwrap()
        .remove("persentase_keketetan");
    baru["sumber_belajar"].as_array_mut().unwrap().pop();
    let path_baru = tulis_seed("lengkap_baru", &baru);
    load_seed(&pool, &path_baru).await.unwrap();

    let nama: String = sqlx::query_scalar("SELECT nama FROM ptn WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nama, "PTN A revised");
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 1);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi").await, 1);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi_rumpun").await, 0);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM rujukan").await, 0);
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM rujukan_metrik").await,
        0
    );
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi_data").await, 1);
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM prodi_data_metrik").await,
        1
    );
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM rumpun_data_metrik").await,
        1
    );
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM sumber_belajar").await,
        1
    );
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM sumber_belajar_topik").await,
        1
    );

    let _ = fs::remove_file(path_awal);
    let _ = fs::remove_file(path_baru);
}

#[tokio::test]
async fn seed_tidak_valid_atau_tidak_ada_tidak_menghapus_data() {
    let pool = setup_pool().await;
    let path_valid = tulis_seed("valid", &seed_lengkap());
    load_seed(&pool, &path_valid).await.unwrap();

    let tidak_valid = json!({
      "ptn": [
        { "id": 1, "nama": "Duplikat" },
        { "id": 1, "nama": "Duplikat" }
      ]
    });
    let path_invalid = tulis_seed("invalid", &tidak_valid);
    assert!(load_seed(&pool, &path_invalid).await.is_err());
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 2);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM rujukan").await, 1);

    load_seed(&pool, "data/tidak-ada.json").await.unwrap();
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 2);
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM rujukan_metrik").await,
        1
    );

    let _ = fs::remove_file(path_valid);
    let _ = fs::remove_file(path_invalid);
}

#[tokio::test]
async fn backup_dibuat_sebelum_replace_seed() {
    let nama_db = format!("ptn_rest_api_seed_backup_{}.db", std::process::id());
    let db_path = std::env::temp_dir().join(&nama_db);
    let prefix = format!("{nama_db}.backup-");
    let dir = std::env::temp_dir();
    for entry in fs::read_dir(&dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = fs::remove_file(entry.path());
        }
    }
    let _ = fs::remove_file(&db_path);

    let url = format!("sqlite:{}?mode=rwc", db_path.display());
    let pool = db::init_pool(&url).await.unwrap();
    db::run_migrations(&pool).await.unwrap();

    let daftar_backup = || -> Vec<std::path::PathBuf> {
        let mut paths: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
            .map(|e| e.path())
            .collect();
        paths.sort();
        paths
    };

    let path_awal = tulis_seed("backup_awal", &seed_lengkap());
    load_seed(&pool, &path_awal).await.unwrap();
    assert!(
        daftar_backup().is_empty(),
        "database kosong tidak boleh dibackup"
    );

    let path_baru = tulis_seed(
        "backup_baru",
        &json!({ "ptn": [{ "id": 1, "nama": "PTN A revised" }] }),
    );
    load_seed(&pool, &path_baru).await.unwrap();
    let setelah_kedua = daftar_backup();
    assert_eq!(setelah_kedua.len(), 1);

    let backup_url = format!("sqlite:{}?mode=ro", setelah_kedua[0].display());
    let backup_pool = db::init_pool(&backup_url).await.unwrap();
    assert_eq!(hitung(&backup_pool, "SELECT COUNT(*) FROM ptn").await, 2);
    assert_eq!(hitung(&backup_pool, "SELECT COUNT(*) FROM prodi").await, 2);

    for _ in 0..3 {
        load_seed(&pool, &path_baru).await.unwrap();
    }
    let akhir = daftar_backup();
    assert_eq!(akhir.len(), 3);
    assert!(!akhir.contains(&setelah_kedua[0]));

    for p in akhir {
        let _ = fs::remove_file(p);
    }
    let _ = fs::remove_file(&path_awal);
    let _ = fs::remove_file(&path_baru);
    let _ = fs::remove_file(&db_path);
}

#[tokio::test]
async fn key_tak_dikenal_menolak_seed_tanpa_menghapus_data() {
    let pool = setup_pool().await;
    let path_valid = tulis_seed("known_valid", &seed_lengkap());
    load_seed(&pool, &path_valid).await.unwrap();

    let typo = json!({
      "prodis": [{ "id": 99, "ptn_id": 1, "nama": "Salah", "jenjang": "S1" }]
    });
    let path_typo = tulis_seed("known_typo", &typo);
    assert!(load_seed(&pool, &path_typo).await.is_err());
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 2);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM prodi").await, 2);
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM rujukan").await, 1);

    let nested_typo = json!({
      "ptn": [{ "id": 1, "nama": "PTN A", "nama_typo": "x" }]
    });
    let path_nested = tulis_seed("known_nested", &nested_typo);
    assert!(load_seed(&pool, &path_nested).await.is_err());
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 2);

    let _ = fs::remove_file(path_valid);
    let _ = fs::remove_file(path_typo);
    let _ = fs::remove_file(path_nested);
}

#[tokio::test]
async fn kegagalan_di_tengah_transaksi_mengembalikan_data_lama() {
    let pool = setup_pool().await;
    let path_valid = tulis_seed("atomic_awal", &seed_lengkap());
    load_seed(&pool, &path_valid).await.unwrap();

    sqlx::query(
        "CREATE TRIGGER gagal_insert_rujukan BEFORE INSERT ON rujukan
         BEGIN SELECT RAISE(ABORT, 'disengaja'); END",
    )
    .execute(&pool)
    .await
    .unwrap();

    let path_baru = tulis_seed(
        "atomic_baru",
        &json!({
          "ptn": [{ "id": 9, "nama": "PTN Baru" }],
          "prodi": [{ "id": 90, "ptn_id": 9, "nama": "Informatika", "jenjang": "S1" }],
          "rujukan": [{
            "prodi_id": 90, "jalur": "snbt", "tahun": 2026, "status": "estimasi",
            "sumber": "https://contoh/rujukan", "diakses_pada": "2026-12-28",
            "catatan": "Estimasi pihak ketiga",
            "metrik": { "skor_total": 650 }
          }]
        }),
    );
    assert!(load_seed(&pool, &path_baru).await.is_err());
    assert_eq!(hitung(&pool, "SELECT COUNT(*) FROM ptn").await, 2);
    assert_eq!(
        hitung(&pool, "SELECT COUNT(*) FROM rujukan_metrik").await,
        1
    );

    let _ = fs::remove_file(path_valid);
    let _ = fs::remove_file(path_baru);
}
