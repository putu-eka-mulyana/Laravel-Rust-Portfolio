use laravel::config::database::ConnectionConfig;
use laravel::testing::MakesHttpRequests;

#[tokio::test]
async fn the_home_page_renders_from_the_database() {
    let path = std::env::temp_dir().join(format!("portfolio-home-{}.sqlite", std::process::id()));
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch(r#"
        CREATE TABLE profiles (id INTEGER, name TEXT, role TEXT, motto TEXT, email TEXT, photo TEXT, cv_url TEXT, fields TEXT, extras TEXT);
        CREATE TABLE skills (id INTEGER, name TEXT, slug TEXT, has_link INTEGER, skill_group TEXT, position INTEGER, embed_order_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE portfolios (id INTEGER, slug TEXT, company TEXT, role TEXT, period TEXT, summary TEXT, has_link INTEGER, position INTEGER, skills_is_null INTEGER, embed_order_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE embeds (id INTEGER, view_key TEXT, slug TEXT, category TEXT, title TEXT, subtitle TEXT, company TEXT, role TEXT, embed_html TEXT, sort_order INTEGER, position INTEGER, skills_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE portfolio_skill (portfolio_id INTEGER, position INTEGER, name TEXT);
        CREATE TABLE embed_skill (embed_id INTEGER, position INTEGER, name TEXT);
        CREATE TABLE portfolio_embed_order (portfolio_id INTEGER, position INTEGER, embed_slug TEXT);
        CREATE TABLE skill_embed_order (skill_id INTEGER, position INTEGER, embed_slug TEXT);
        INSERT INTO profiles VALUES (1, 'Test Owner', 'Developer', '', '', '', '', '["name","role"]', '{}');
    "#).unwrap();
    drop(connection);
    let url = format!("sqlite://{}", path.display());
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("SESSION_DRIVER", "memory")
        .with_env("CACHE_STORE", "memory")
        .with_env("QUEUE_CONNECTION", "sync")
        .with_config(move |config, _| {
            config.database.default = "sqlite".into();
            config.database.add_connection("sqlite", ConnectionConfig::new(url));
        })
        .create();
    app.get("/").await.assert_ok().assert_see("Test Owner");
    drop(app);
    std::fs::remove_file(path).unwrap();
}
