use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE IF NOT EXISTS images (id INTEGER PRIMARY KEY AUTOINCREMENT, disk VARCHAR(32) NOT NULL, path VARCHAR(255) NOT NULL, original_name TEXT NOT NULL, mime_type VARCHAR(255) NOT NULL, size INTEGER NOT NULL, created_at DATETIME, updated_at DATETIME, UNIQUE (disk, path))").statement().await?;
    Ok(())
}
