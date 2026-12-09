use crate::portfolio_data;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn show(Params(company): Params<String>, request: Request) -> laravel::Result<Page> {
    let data = portfolio_data::load()?;
    let entry = request.uri().query().and_then(|query| {
        query.split('&').find_map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            (key == "entry").then_some(value)
        })
    });
    let item = portfolio_data::company_item(&data, &company, entry).ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "View",
        props! { profile => data["profile"].clone(), item => item },
    ))
}
