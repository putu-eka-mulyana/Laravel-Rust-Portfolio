use crate::portfolio_data;
use laravel::http::Download;
use laravel::prelude::{IntoResponse, Redirect, Response};
use laravel::session::Session;

fn pdf_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

pub async fn cv() -> laravel::Result<Download> {
    let data = portfolio_data::load()?;
    let profile = &data["profile"];
    let name = profile["name"].as_str().unwrap_or("");
    let role = profile["role"].as_str().unwrap_or("");
    let text = pdf_escape(&deunicode::deunicode(&format!("{name} - {role}")));
    let stream = format!("BT /F1 16 Tf 50 750 Td ({text}) Tj ET");

    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{}\nendstream", stream.len(), stream),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
    ];

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{}\nendobj\n", index + 1, object));
    }

    let xref = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for offset in offsets {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer << /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));

    Ok(Download::new("cv-casper-pratama.pdf", pdf).content_type("application/pdf"))
}

pub async fn sample_csv(session: Session) -> laravel::Result<Response> {
    if !session.get::<bool>("admin_authenticated").unwrap_or(false) {
        return Ok(Redirect::to("/admin").into_response());
    }
    Ok(Download::new("portfolios-sample.csv", "company,role,period,summary,slug,skills\n\"Nusantara Pay\",\"Senior Backend Engineer\",\"2024 — Present\",\"Built Laravel + Rust payment reconciliation engine.\",fintech-ledger-core,\"Laravel,Rust,PostgreSQL\"\n\"Artha Logistics\",\"Java & Integration Engineer\",\"2022 — 2024\",\"Warehouse synchronization service for 120k+ daily SKU updates.\",enterprise-erp-bridge,\"Java,Docker\"\n").content_type("text/csv; charset=UTF-8").into_response())
}
