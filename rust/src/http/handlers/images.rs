use laravel::config::Section;
use laravel::http::{Json, Request, UploadedFile};
use laravel::prelude::{IntoResponse, Redirect, Response};
use laravel::routing::Params;
use laravel::session::Session;
use laravel::storage::{self, FileResponse};
use rusqlite::{OptionalExtension, params};
use serde_json::{Value, json};

#[derive(Debug, Clone, Section)]
pub struct PortfolioImages {
    #[env("PORTFOLIO_FILESYSTEM_DISK", default = "public")]
    pub disk: String,
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
struct ImageUpload {
    #[validate(required, image, max_kilobytes(5120))]
    image: UploadedFile,
}

pub async fn upload(session: Session, request: Request) -> laravel::Result<Response> {
    if session.get::<bool>("admin_authenticated") != Some(true) {
        return Ok(Redirect::to("/admin").into_response());
    }
    let image = request.validate::<ImageUpload>().await?.image;
    let config = laravel::config();
    let disk_name = config
        .get::<PortfolioImages>()
        .map_or("public", |settings| settings.disk.as_str());
    let disk = storage::disk(disk_name)?;
    let path = disk.put_file("uploads", &image).await?;

    let result = (|| -> laravel::Result<()> {
        let connection = crate::admin_data::open_connection()?;
        connection.execute(
            "INSERT INTO images (disk, path, original_name, mime_type, size, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, datetime('now'), datetime('now'))",
            params![disk_name, path, image.client_name(), image.content_type(), image.size() as i64],
        )?;
        Ok(())
    })();
    if let Err(error) = result {
        if let Err(cleanup_error) = disk.delete(&path).await {
            laravel::report(cleanup_error);
        }
        return Err(error);
    }

    let filename = path.rsplit('/').next().unwrap_or(&path);
    Ok(Json(json!({ "filename": filename, "url": format!("/uploads/{filename}") })).into_response())
}

pub async fn serve(Params(filename): Params<String>) -> laravel::Result<FileResponse> {
    if !is_plain_filename(&filename) {
        return Err(laravel::abort(404));
    }
    let path = format!("uploads/{filename}");
    let connection = crate::admin_data::open_connection()?;
    let disk_name: Option<String> = connection
        .query_row(
            "SELECT disk FROM images WHERE path = ?1 ORDER BY id LIMIT 1",
            [&path],
            |row| row.get(0),
        )
        .optional()?;
    storage::disk(disk_name.as_deref().unwrap_or("public"))?.response(&path)
}

pub async fn destroy(session: Session, Params(filename): Params<String>) -> laravel::Result<Redirect> {
    if session.get::<bool>("admin_authenticated") != Some(true) {
        return Ok(Redirect::to("/admin"));
    }
    if !is_plain_filename(&filename) {
        return Err(laravel::abort(404));
    }
    let path = format!("uploads/{filename}");
    let connection = crate::admin_data::open_connection()?;
    let disk_name: String = connection
        .query_row(
            "SELECT disk FROM images WHERE path = ?1 ORDER BY id LIMIT 1",
            [&path],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| laravel::abort(404))?;
    storage::disk(&disk_name)?.delete(&path).await?;
    connection.execute(
        "DELETE FROM images WHERE disk = ?1 AND path = ?2",
        params![disk_name, path],
    )?;
    Ok(Redirect::back().with("success", "Image deleted."))
}

fn is_plain_filename(filename: &str) -> bool {
    !(filename.is_empty() || filename == "." || filename == ".." || filename.contains(['/', '\\', '\0']))
}

pub fn list_uploads() -> laravel::Result<Vec<Value>> {
    let connection = crate::admin_data::open_connection()?;
    let mut statement = connection.prepare("SELECT path FROM images ORDER BY id")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut uploads = Vec::new();
    for row in rows {
        let path = row?;
        let filename = path.rsplit('/').next().unwrap_or(&path);
        let mut encoded = String::new();
        for byte in filename.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                encoded.push(char::from(byte));
            } else {
                use std::fmt::Write;
                write!(encoded, "%{byte:02X}").expect("writing to a string cannot fail");
            }
        }
        uploads.push(json!({"filename": filename, "url": format!("/uploads/{encoded}")}));
    }
    Ok(uploads)
}
