use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use laravel::config::database::ConnectionConfig;
use laravel::testing::MakesHttpRequests;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
const JPEG: &[u8] = b"\xff\xd8\xff\xe0\0\x10JFIF\0portfolio-image";

struct Site {
    repo: PathBuf,
}

impl Site {
    fn new() -> Self {
        let repo = std::env::temp_dir().join(format!(
            "portfolio-assets-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        let assets = repo.join("rust/public/build/assets");
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(
            assets.join("app-abc123.js"),
            "export const value = 'portfolio';\n".repeat(2000),
        )
        .unwrap();
        std::fs::write(
            repo.join("rust/public/favicon.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        )
        .unwrap();

        let uploads = repo.join("storage/app/public/uploads");
        std::fs::create_dir_all(&uploads).unwrap();
        std::fs::write(uploads.join("photo.jpg"), JPEG).unwrap();
        let connection = rusqlite::Connection::open(repo.join("test.sqlite")).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE images (id INTEGER PRIMARY KEY, disk TEXT NOT NULL, path TEXT NOT NULL, original_name TEXT NOT NULL, mime_type TEXT NOT NULL, size INTEGER NOT NULL, created_at TEXT, updated_at TEXT);
                 INSERT INTO images (disk, path, original_name, mime_type, size) VALUES ('public', 'uploads/photo.jpg', 'photo.jpg', 'image/jpeg', 30);",
            )
            .unwrap();
        Self { repo }
    }

    fn app(&self) -> laravel::Application {
        let url = format!("sqlite://{}", self.repo.join("test.sqlite").display());
        app::configure()
            .for_testing(self.repo.join("rust"))
            .with_env("SESSION_DRIVER", "memory")
            .with_env("CACHE_STORE", "memory")
            .with_env("QUEUE_CONNECTION", "sync")
            .with_config(move |config, _| {
                config.database.default = "sqlite".into();
                config.database.add_connection("sqlite", ConnectionConfig::new(url));
            })
            .create()
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.repo).unwrap();
    }
}

#[tokio::test]
async fn built_assets_are_compressed_and_cached_for_a_year() {
    let site = Site::new();
    let app = site.app();

    app.get("/build/assets/app-abc123.js")
        .header("accept-encoding", "gzip")
        .await
        .assert_ok()
        .assert_header("content-encoding", "gzip")
        .assert_header_contains("cache-control", "max-age=31536000")
        .assert_header_contains("cache-control", "immutable");
}

#[tokio::test]
async fn other_public_files_are_not_cached_as_immutable() {
    let site = Site::new();
    let app = site.app();

    let response = app.get("/favicon.svg").await;

    response.assert_ok();
    assert!(!response.header("cache-control").unwrap_or("").contains("immutable"));
}

#[tokio::test]
async fn uploaded_images_are_cacheable_without_starting_a_session() {
    let site = Site::new();
    let app = site.app();

    let response = app.get("/uploads/photo.jpg").await;

    response
        .assert_ok()
        .assert_header("content-type", "image/jpeg")
        .assert_header_contains("cache-control", "public")
        .assert_header_contains("cache-control", "max-age=604800")
        .assert_header_contains("cache-control", "immutable")
        .assert_header_missing("set-cookie");
    assert_eq!(response.text(), String::from_utf8_lossy(JPEG));
}
