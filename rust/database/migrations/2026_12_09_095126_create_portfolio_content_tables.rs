use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE IF NOT EXISTS portfolio_data_lock (id INTEGER PRIMARY KEY)").statement().await?;
    tx.query("INSERT OR IGNORE INTO portfolio_data_lock (id) VALUES (1)").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS profiles (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, role TEXT, motto TEXT, email TEXT, photo TEXT, cv_url TEXT, fields TEXT NOT NULL, extras TEXT NOT NULL)").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS skills (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, skill_group VARCHAR, position INTEGER NOT NULL, slug TEXT, has_link BOOLEAN, embed_order_is_null BOOLEAN NOT NULL DEFAULT 0, fields TEXT NOT NULL, extras TEXT NOT NULL)").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS portfolios (id INTEGER PRIMARY KEY AUTOINCREMENT, position INTEGER NOT NULL, slug TEXT, company TEXT, role TEXT, period TEXT, summary TEXT, has_link BOOLEAN, skills_is_null BOOLEAN NOT NULL DEFAULT 0, embed_order_is_null BOOLEAN NOT NULL DEFAULT 0, fields TEXT NOT NULL, extras TEXT NOT NULL)").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS embeds (id INTEGER PRIMARY KEY AUTOINCREMENT, view_key TEXT NOT NULL, position INTEGER NOT NULL, slug TEXT, category TEXT, title TEXT, subtitle TEXT, company TEXT, role TEXT, embed_html TEXT, sort_order INTEGER, skills_is_null BOOLEAN NOT NULL DEFAULT 0, fields TEXT NOT NULL, extras TEXT NOT NULL)").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS portfolio_skill (portfolio_id INTEGER NOT NULL REFERENCES portfolios(id) ON DELETE CASCADE, skill_id INTEGER NOT NULL REFERENCES skills(id) ON DELETE CASCADE, position INTEGER NOT NULL, name TEXT NOT NULL, PRIMARY KEY (portfolio_id, position))").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS embed_skill (embed_id INTEGER NOT NULL REFERENCES embeds(id) ON DELETE CASCADE, skill_id INTEGER NOT NULL REFERENCES skills(id) ON DELETE CASCADE, position INTEGER NOT NULL, name TEXT NOT NULL, PRIMARY KEY (embed_id, position))").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS portfolio_embed_order (portfolio_id INTEGER NOT NULL REFERENCES portfolios(id) ON DELETE CASCADE, position INTEGER NOT NULL, embed_slug TEXT NOT NULL, PRIMARY KEY (portfolio_id, position))").statement().await?;
    tx.query("CREATE TABLE IF NOT EXISTS skill_embed_order (skill_id INTEGER NOT NULL REFERENCES skills(id) ON DELETE CASCADE, position INTEGER NOT NULL, embed_slug TEXT NOT NULL, PRIMARY KEY (skill_id, position))").statement().await?;
    Ok(())
}
