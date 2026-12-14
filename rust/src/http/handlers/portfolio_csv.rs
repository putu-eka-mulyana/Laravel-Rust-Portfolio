use crate::admin_data;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct ImportPortfolio {
    #[validate(required, extensions("csv", "txt"), max_kilobytes(2048))]
    csv: UploadedFile,
}

fn parse_portfolios(bytes: &[u8]) -> Result<Vec<Value>, csv::Error> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes);
    let mut portfolios = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let record = record?;
        if record.len() < 4 {
            continue;
        }
        let company = record.get(0).unwrap_or("").trim();
        let role = record.get(1).unwrap_or("").trim();
        let period = record.get(2).unwrap_or("").trim();
        let summary = record.get(3).unwrap_or("").trim();
        if (index == 0 && company.eq_ignore_ascii_case("company"))
            || [company, role, period, summary].iter().any(|field| field.is_empty())
        {
            continue;
        }
        let slug = record.get(4).unwrap_or("").trim();
        let skills: Vec<&str> = record
            .get(5)
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|skill| !skill.is_empty())
            .collect();
        portfolios.push(json!({"company": company, "role": role, "period": period, "summary": summary, "slug": if slug.is_empty() { None } else { Some(slug) }, "skills": skills}));
    }
    Ok(portfolios)
}

pub async fn import(session: Session, request: Request) -> laravel::Result<Redirect> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin"));
    }
    let form = request.validate::<ImportPortfolio>().await?;
    let bytes = form.csv.bytes().await?;
    let portfolios = parse_portfolios(&bytes)?;
    if portfolios.is_empty() {
        let mut errors = InvalidInput::new();
        errors.add("csv", "No valid portfolio rows found in CSV.");
        return Err(errors.into());
    }
    let portfolios = match admin_data::validate_portfolios(&json!({ "portfolios": portfolios })) {
        Ok(portfolios) => portfolios,
        Err(_) => {
            let mut errors = InvalidInput::new();
            errors.add("csv", "One or more CSV rows exceed the allowed field lengths.");
            return Err(errors.into());
        }
    };
    let mut connection = admin_data::open_connection()?;
    admin_data::append_portfolios(&mut connection, &portfolios)?;
    Ok(Redirect::back().with("success", format!("{} portfolio items imported.", portfolios.len())))
}

#[cfg(test)]
mod tests {
    use super::parse_portfolios;

    #[test]
    fn preserves_quoted_commas_and_skips_incomplete_rows() {
        let data = b"company,role,period,summary,slug,skills\nAcme,Engineer,2025,\"Hello, world\",,\"Rust, SQLite\"\nBroken,,,missing,,\n";
        let rows = parse_portfolios(data).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["summary"], "Hello, world");
        assert_eq!(rows[0]["skills"], serde_json::json!(["Rust", "SQLite"]));
        assert_eq!(rows[0]["slug"], serde_json::Value::Null);
    }
}
