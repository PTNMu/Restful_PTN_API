mod migrations;
mod seed;

pub mod prodi_data;
pub mod ptn;
pub mod rujukan;
pub mod rumpun;
pub mod sumber_belajar;

use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

use crate::error::AppError;

pub type DbPool = SqlitePool;

pub use migrations::run_migrations;
pub use seed::load_seed;
#[cfg(test)]
pub(crate) use seed::validate_seed;

pub async fn init_pool(database_url: &str) -> Result<DbPool, AppError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;

    Ok(pool)
}
