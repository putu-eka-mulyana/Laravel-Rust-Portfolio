use crate::admin_data::{self, AdminDataError};
use laravel::http::Request;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::InvalidInput;
use serde_json::Value;

fn finish(result: Result<(), AdminDataError>, message: &str) -> laravel::Result<Redirect> {
    match result {
        Ok(()) => Ok(Redirect::back().with("success", message)),
        Err(AdminDataError::Invalid(field)) => {
            let mut errors = InvalidInput::new();
            let message = if field == "title" {
                "The title must produce a unique, non-empty slug.".to_owned()
            } else {
                format!("The {field} field is invalid.")
            };
            errors.add(field, message);
            Ok(Redirect::back().with_errors(errors))
        }
        Err(AdminDataError::NotFound) => Err(laravel::abort(404)),
        Err(error) => Err(laravel::Error::new(500, error)),
    }
}

pub async fn update_profile(session: Session, request: Request) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let input: Value = request.parse()?;
    let mut db = admin_data::open_connection().map_err(|e| laravel::Error::new(500, e))?;
    finish(admin_data::update_profile(&mut db, &input), "Profile updated.")
}
pub async fn update_skills(session: Session, request: Request) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let input: Value = request.parse()?;
    let mut db = admin_data::open_connection().map_err(|e| laravel::Error::new(500, e))?;
    finish(admin_data::update_skills(&mut db, &input), "Skills updated.")
}
pub async fn update_portfolios(session: Session, request: Request) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let input: Value = request.parse()?;
    let mut db = admin_data::open_connection().map_err(|e| laravel::Error::new(500, e))?;
    finish(admin_data::update_portfolios(&mut db, &input), "Portfolios updated.")
}
pub async fn save_view(session: Session, request: Request) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let input: Value = request.parse()?;
    let mut db = admin_data::open_connection().map_err(|e| laravel::Error::new(500, e))?;
    finish(admin_data::save_view(&mut db, &input), "View embed saved.")
}
pub async fn delete_view(session: Session, Params(slug): Params<String>) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let mut db = admin_data::open_connection().map_err(|e| laravel::Error::new(500, e))?;
    finish(admin_data::delete_view(&mut db, &slug), "View embed deleted.")
}
