use crate::config::services::PortfolioAdmin;
use crate::portfolio_data;
use laravel::config::Section;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};
use subtle::ConstantTimeEq;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
}
pub async fn login_page(session: Session) -> laravel::Result<Response> {
    if session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin/dashboard").into_response());
    }
    let data = portfolio_data::load()?;
    Ok(inertia::render("Admin/Login", props! { profile => data["profile"].clone() }).into_response())
}

pub async fn login(
    session: Session,
    config: Section<PortfolioAdmin>,
    form: ValidRequest<Login>,
) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("portfolio-login:{}|{}", form.email.to_lowercase(), form.request().ip());
    rate_limit::check(&key, limit).await??;
    let valid = match (&config.email, &config.password_hash) {
        (Some(email), Some(hash)) if !email.is_empty() && !hash.is_empty() => {
            let email_matches = bool::from(email.as_bytes().ct_eq(form.email.as_bytes()));
            let password = form.password.clone();
            let hash = hash.clone();
            let password_matches =
                tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash).unwrap_or(false)).await?;
            email_matches && password_matches
        }
        _ => false,
    };
    if !valid {
        rate_limit::hit(&key, limit).await?;
        let mut errors = InvalidInput::new();
        errors.add("email", "Invalid admin credentials.");
        return Err(errors.into());
    }
    rate_limit::clear(&key).await?;
    session.regenerate()?;
    session.put("admin_authenticated", true);
    Ok(Redirect::to("/admin/dashboard"))
}

pub async fn dashboard(session: Session) -> laravel::Result<Response> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin").into_response());
    }
    let data = portfolio_data::load()?;
    let uploads = super::images::list_uploads()?;
    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            profile => data["profile"].clone(),
            skills => data["skills"].clone(),
            portfolios => data["portfolios"].clone(),
            views => data["views"].clone(),
            uploads => uploads,
        },
    )
    .into_response())
}

pub async fn logout(session: Session) -> laravel::Result<Redirect> {
    session.invalidate()?;
    Ok(Redirect::to("/admin"))
}
