use sqlx::{sqlite::SqlitePool, Sqlite, Pool};
use crate::error::Result;

pub async fn init_db() -> Result<Pool<Sqlite>> {
    let data_dir = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(".data");

    std::fs::create_dir_all(&data_dir)?;

    let db_path = data_dir.join("fileatlas.db");
    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());

    let pool = SqlitePool::connect(&db_url).await?;

    run_migrations(&pool).await?;

    Ok(pool)
}

async fn run_migrations(pool: &Pool<Sqlite>) -> Result<()> {
    let result = sqlx::migrate!("./migrations").run(pool).await;

    match result {
        Ok(_) => println!("Migrations are done"),
        Err(e) => eprintln!("Failed to execute migration {}", e),
    }
    Ok(())
}
