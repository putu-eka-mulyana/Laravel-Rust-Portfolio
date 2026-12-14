use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use laravel::config::database::ConnectionConfig;
use laravel::config::filesystems::LocalDisk;
use laravel::http::client::Attachment;
use laravel::testing::MakesHttpRequests;
use serde_json::json;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89";

struct Fixture {
    root: PathBuf,
    app: laravel::Application,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "portfolio-images-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        let connection = rusqlite::Connection::open(root.join("test.sqlite")).unwrap();
        connection.execute_batch("CREATE TABLE images (id INTEGER PRIMARY KEY, disk TEXT NOT NULL, path TEXT NOT NULL, original_name TEXT NOT NULL, mime_type TEXT NOT NULL, size INTEGER NOT NULL, created_at TEXT, updated_at TEXT, UNIQUE(disk, path));").unwrap();
        drop(connection);
        let base = root.clone();
        let app = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .with_config(move |config, _| {
                config.app.base_path = base;
                config.app.key = Some(laravel::crypt::Encrypter::generate_key(
                    laravel::crypt::Cipher::Aes256Cbc,
                ));
                config.session.driver = laravel::config::session::Driver::Memory;
                config.database.default = "sqlite".into();
                config
                    .database
                    .add_connection("sqlite", ConnectionConfig::new("sqlite://test.sqlite"));
                config.filesystems.add_disk("public", LocalDisk::new("public"));
                config.filesystems.add_disk("other", LocalDisk::new("other"));
                config.set(app::http::handlers::images::PortfolioImages { disk: "other".into() });
            })
            .with_routing(|routing, _| {
                routing.web(|route| {
                    route.post("/admin/uploads", app::http::handlers::images::upload);
                    route.delete("/admin/uploads/{filename}", app::http::handlers::images::destroy);
                    route.put("/admin/profile", app::http::handlers::admin_crud::update_profile);
                    route.put("/admin/skills", app::http::handlers::admin_crud::update_skills);
                    route.put("/admin/portfolios", app::http::handlers::admin_crud::update_portfolios);
                    route.put("/admin/views", app::http::handlers::admin_crud::save_view);
                    route.delete("/admin/views/{slug}", app::http::handlers::admin_crud::delete_view);
                    route.post(
                        "/admin/portfolios/import-csv",
                        app::http::handlers::portfolio_csv::import,
                    );
                    route.get(
                        "/admin/portfolios/sample-csv",
                        app::http::handlers::downloads::sample_csv,
                    );
                    route.get("/uploads/{filename}", app::http::handlers::images::serve);
                });
            })
            .create();
        Self { root, app }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).unwrap();
    }
}

#[tokio::test]
async fn uploads_require_the_admin_session_before_validation() {
    let fixture = Fixture::new();
    fixture
        .app
        .post("/admin/uploads")
        .header("accept", "application/json")
        .await
        .assert_redirect_to("/admin");
}

#[tokio::test]
async fn admin_actions_redirect_guests_before_validating_input() {
    let fixture = Fixture::new();
    for path in ["/admin/profile", "/admin/skills", "/admin/portfolios", "/admin/views"] {
        fixture.app.put(path).await.assert_redirect_to("/admin");
    }
    fixture
        .app
        .delete("/admin/views/test")
        .await
        .assert_redirect_to("/admin");
    fixture
        .app
        .post("/admin/portfolios/import-csv")
        .await
        .assert_redirect_to("/admin");
    fixture
        .app
        .get("/admin/portfolios/sample-csv")
        .await
        .assert_redirect_to("/admin");
    fixture
        .app
        .delete("/admin/uploads/photo.png")
        .await
        .assert_redirect_to("/admin");
}

#[tokio::test]
async fn uploads_reject_missing_nonimage_and_oversized_files() {
    let fixture = Fixture::new();
    fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .await
        .assert_status(422);
    fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .attach("image", Attachment::from_data("not an image", "photo.png"))
        .await
        .assert_status(422);
    let mut image = vec![0; 5 * 1024 * 1024 + 1];
    image[..PNG.len()].copy_from_slice(PNG);
    fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .attach("image", Attachment::from_data(image, "photo.png"))
        .await
        .assert_status(422);
}

#[tokio::test]
async fn upload_records_metadata_and_serves_the_configured_disk() {
    let fixture = Fixture::new();
    let response = fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .attach("image", Attachment::from_data(PNG, "original.txt"))
        .await;
    response.assert_ok();
    let data = response.json();
    let filename = data["filename"].as_str().unwrap();
    assert!(filename.ends_with(".png"));
    assert_ne!(filename, "original.txt");
    assert_eq!(data["url"], format!("/uploads/{filename}"));
    assert_eq!(
        std::fs::read(fixture.root.join("other/uploads").join(filename)).unwrap(),
        PNG
    );
    let connection = rusqlite::Connection::open(fixture.root.join("test.sqlite")).unwrap();
    let metadata: (String, String, String, String, i64) = connection
        .query_row(
            "SELECT disk, path, original_name, mime_type, size FROM images",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .unwrap();
    assert_eq!(
        metadata,
        (
            "other".into(),
            format!("uploads/{filename}"),
            "original.txt".into(),
            "image/png".into(),
            PNG.len() as i64
        )
    );
    let served = fixture.app.get(format!("/uploads/{filename}")).await;
    served.assert_ok().assert_header("content-type", "image/png");
    assert_eq!(served.text(), String::from_utf8_lossy(PNG));
    fixture.app.get("/uploads/missing.png").await.assert_status(404);
}

#[tokio::test]
async fn legacy_public_files_and_encoded_dashboard_urls_are_preserved() {
    let fixture = Fixture::new();
    let uploads = fixture.root.join("public/uploads");
    std::fs::create_dir_all(&uploads).unwrap();
    std::fs::write(uploads.join("legacy.png"), PNG).unwrap();
    fixture.app.get("/uploads/legacy.png").await.assert_ok();
    let connection = rusqlite::Connection::open(fixture.root.join("test.sqlite")).unwrap();
    connection.execute("INSERT INTO images (disk, path, original_name, mime_type, size) VALUES ('public', 'uploads/a b.png', 'a b.png', 'image/png', 1)", []).unwrap();
    let listed = fixture
        .app
        .scope(async || app::http::handlers::images::list_uploads())
        .await
        .unwrap();
    assert_eq!(
        listed,
        vec![json!({"filename": "a b.png", "url": "/uploads/a%20b.png"})]
    );
}

#[tokio::test]
async fn database_failure_removes_the_stored_upload() {
    let fixture = Fixture::new();
    rusqlite::Connection::open(fixture.root.join("test.sqlite"))
        .unwrap()
        .execute("DROP TABLE images", [])
        .unwrap();
    fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .attach("image", Attachment::from_data(PNG, "photo.png"))
        .await
        .assert_status(500);
    assert_eq!(
        std::fs::read_dir(fixture.root.join("other/uploads")).unwrap().count(),
        0
    );
}

async fn upload_png(fixture: &Fixture, bytes: Vec<u8>) -> String {
    let response = fixture
        .app
        .post("/admin/uploads")
        .with_session(json!({"admin_authenticated": true}))
        .header("accept", "application/json")
        .attach("image", Attachment::from_data(bytes, "photo.png"))
        .await;
    response.assert_ok();
    response.json()["filename"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn deleting_an_upload_removes_its_file_and_record_only() {
    let fixture = Fixture::new();
    let keep = upload_png(&fixture, PNG.to_vec()).await;
    let remove = upload_png(&fixture, [PNG, b"x"].concat()).await;
    assert_ne!(keep, remove);

    fixture
        .app
        .delete(format!("/admin/uploads/{remove}"))
        .with_session(json!({"admin_authenticated": true}))
        .await
        .assert_redirect();

    assert!(!fixture.root.join("other/uploads").join(&remove).exists());
    assert!(fixture.root.join("other/uploads").join(&keep).exists());
    fixture.app.get(format!("/uploads/{remove}")).await.assert_status(404);
    fixture.app.get(format!("/uploads/{keep}")).await.assert_ok();
    let connection = rusqlite::Connection::open(fixture.root.join("test.sqlite")).unwrap();
    let paths: Vec<String> = connection
        .prepare("SELECT path FROM images")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(paths, vec![format!("uploads/{keep}")]);
}

#[tokio::test]
async fn deleting_an_unknown_upload_returns_not_found() {
    let fixture = Fixture::new();
    let keep = upload_png(&fixture, PNG.to_vec()).await;

    fixture
        .app
        .delete("/admin/uploads/missing.png")
        .with_session(json!({"admin_authenticated": true}))
        .await
        .assert_status(404);

    assert!(fixture.root.join("other/uploads").join(keep).exists());
}
