use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
pub async fn init_db(db_path: &str) -> Result<SqlitePool, sqlx::Error> {
    let connection_string = format!("sqlite://{}?mode=rwc", db_path);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&connection_string)
        .await?;

    sqlx::query("CREATE TABLE IF NOT EXISTS _dummy (id INTEGER PRIMARY KEY);")
        .execute(&pool)
        .await?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| sqlx::Error::Migrate(Box::new(e)))?;

    Ok(pool)
}
