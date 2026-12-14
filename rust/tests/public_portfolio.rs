use app::portfolio_data::{company_item, home_data, load_from_connection, skill_item};
use rusqlite::Connection;

fn fixture() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(r#"
        CREATE TABLE profiles (id INTEGER, name TEXT, role TEXT, motto TEXT, email TEXT, photo TEXT, cv_url TEXT, fields TEXT, extras TEXT);
        CREATE TABLE skills (id INTEGER, name TEXT, slug TEXT, has_link INTEGER, skill_group TEXT, position INTEGER, embed_order_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE portfolios (id INTEGER, slug TEXT, company TEXT, role TEXT, period TEXT, summary TEXT, has_link INTEGER, position INTEGER, skills_is_null INTEGER, embed_order_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE embeds (id INTEGER, view_key TEXT, slug TEXT, category TEXT, title TEXT, subtitle TEXT, company TEXT, role TEXT, embed_html TEXT, sort_order INTEGER, position INTEGER, skills_is_null INTEGER, fields TEXT, extras TEXT);
        CREATE TABLE portfolio_skill (portfolio_id INTEGER, position INTEGER, name TEXT);
        CREATE TABLE embed_skill (embed_id INTEGER, position INTEGER, name TEXT);
        CREATE TABLE portfolio_embed_order (portfolio_id INTEGER, position INTEGER, embed_slug TEXT);
        CREATE TABLE skill_embed_order (skill_id INTEGER, position INTEGER, embed_slug TEXT);
        INSERT INTO profiles VALUES (1,'Ada','Developer',NULL,NULL,'/uploads/photo.png',NULL,'["name","role","photo"]','{"custom":42}');
        INSERT INTO skills VALUES (1,'Rust',NULL,0,'used_at_work',0,0,'["name","embed_order"]','[]');
        INSERT INTO portfolios VALUES (1,'acme','Acme','Engineer','2025','<safe>',NULL,0,0,0,'["slug","company","role","period","summary","skills","embed_order"]','{}');
        INSERT INTO portfolio_skill VALUES (1,0,'Rust');
        INSERT INTO embeds VALUES (1,'one',NULL,NULL,'First',NULL,NULL,NULL,'<p>first</p>',1,0,0,'["title","embedHtml","order","skills"]','{}');
        INSERT INTO embeds VALUES (2,'two',NULL,NULL,'Second',NULL,NULL,NULL,'<p>second</p>',2,1,0,'["title","embedHtml","order","skills"]','{}');
        INSERT INTO embed_skill VALUES (1,0,'RUST'), (2,0,'Rust');
        INSERT INTO skill_embed_order VALUES (1,0,'two');
        INSERT INTO portfolio_embed_order VALUES (1,0,'two');
    "#).unwrap();
    db
}

#[test]
fn home_preserves_fields_relations_and_derives_links() {
    let data = home_data(load_from_connection(&fixture()).unwrap());
    assert_eq!(data["profile"]["photo"], "/uploads/photo.png");
    assert_eq!(data["profile"]["custom"], 42);
    assert_eq!(data["skills"]["used_at_work"][0]["slug"], "rust");
    assert_eq!(data["skills"]["used_at_work"][0]["hasLink"], true);
    assert_eq!(data["portfolios"][0]["skills"][0], "Rust");
}

#[test]
fn skill_and_company_use_relevant_embeds_and_custom_order() {
    let db = fixture();
    db.execute_batch(r#"UPDATE embeds SET extras='{"portfolioKey":"portfolio-1"}'"#)
        .unwrap();
    let data = load_from_connection(&db).unwrap();
    for item in [
        skill_item(&data, "rust").unwrap(),
        company_item(&data, "acme", Some("0")).unwrap(),
    ] {
        let html = item["embedHtml"].as_str().unwrap();
        assert!(html.find("second").unwrap() < html.find("first").unwrap());
    }
    assert!(skill_item(&data, "unknown").is_none());
    assert!(company_item(&data, "acme", Some("1")).is_none());
}

#[test]
fn explicit_link_limits_embed_to_its_portfolio_even_when_skills_match() {
    let db = fixture();
    db.execute_batch(r#"
        INSERT INTO portfolios VALUES (2,'beta','Beta','Developer','2025','Beta summary',NULL,1,0,0,'["slug","company","role","period","summary","skills","embed_order"]','{}');
        INSERT INTO portfolio_skill VALUES (2,0,'Rust');
        UPDATE embeds SET extras='{"portfolioKey":"portfolio-2"}' WHERE view_key='one';
    "#).unwrap();
    let data = load_from_connection(&db).unwrap();
    let acme = company_item(&data, "acme", Some("0")).unwrap();
    let beta = company_item(&data, "beta", Some("1")).unwrap();
    let acme_html = acme["embedHtml"].as_str().unwrap();
    let beta_html = beta["embedHtml"].as_str().unwrap();
    assert!(!acme_html.contains("<p>first</p>"));
    assert!(!acme_html.contains("<p>second</p>"));
    assert!(acme_html.contains("&lt;safe&gt;"));
    assert!(beta_html.contains("<p>first</p>"));
    assert!(!beta_html.contains("<p>second</p>"));
    assert!(
        skill_item(&data, "rust").unwrap()["embedHtml"]
            .as_str()
            .unwrap()
            .contains("<p>first</p>")
    );
}

#[test]
fn unlinked_embed_is_served_at_its_own_view_and_on_no_company_page() {
    let db = fixture();
    db.execute_batch(r#"
        INSERT INTO embeds VALUES (3,'solo',NULL,NULL,'Solo',NULL,NULL,NULL,'<p>solo</p>',3,2,0,'["title","embedHtml","order","skills"]','{}');
        INSERT INTO embed_skill VALUES (3,0,'Rust');
    "#).unwrap();
    let data = load_from_connection(&db).unwrap();
    let view = skill_item(&data, "solo").unwrap();
    assert!(view["embedHtml"].as_str().unwrap().contains("<p>solo</p>"));
    assert_eq!(view["title"], "Solo");
    let acme = company_item(&data, "acme", Some("0")).unwrap();
    assert!(!acme["embedHtml"].as_str().unwrap().contains("<p>solo</p>"));
}

#[test]
fn missing_tables_return_an_error_instead_of_empty_portfolio() {
    let db = Connection::open_in_memory().unwrap();
    assert!(load_from_connection(&db).is_err());
}
