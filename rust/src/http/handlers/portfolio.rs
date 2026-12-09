use crate::portfolio_data;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn home() -> laravel::Result<Page> {
    let data = portfolio_data::home_data(portfolio_data::load()?);
    Ok(inertia::render(
        "Home",
        props! {
            profile => data["profile"].clone(),
            skills => data["skills"].clone(),
            portfolios => data["portfolios"].clone(),
        },
    ))
}

pub async fn view(Params(slug): Params<String>) -> laravel::Result<Page> {
    let data = portfolio_data::load()?;
    let item = portfolio_data::skill_item(&data, &slug).ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "View",
        props! { profile => data["profile"].clone(), item => item },
    ))
}
