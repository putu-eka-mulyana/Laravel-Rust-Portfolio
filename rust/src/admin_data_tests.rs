use super::*;
use serde_json::json;

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("
        PRAGMA foreign_keys=ON;
        CREATE TABLE portfolio_data_lock (id INTEGER PRIMARY KEY);
        INSERT INTO portfolio_data_lock VALUES (1);
        CREATE TABLE profiles (id INTEGER PRIMARY KEY, name TEXT,role TEXT,motto TEXT,email TEXT,photo TEXT,cv_url TEXT,fields TEXT NOT NULL,extras TEXT NOT NULL);
        CREATE TABLE skills (id INTEGER PRIMARY KEY, name TEXT NOT NULL,slug TEXT,skill_group TEXT,position INTEGER NOT NULL,has_link BOOLEAN,embed_order_is_null BOOLEAN NOT NULL DEFAULT 0,fields TEXT NOT NULL,extras TEXT NOT NULL);
        CREATE TABLE portfolios (id INTEGER PRIMARY KEY,position INTEGER NOT NULL,slug TEXT,company TEXT,role TEXT,period TEXT,summary TEXT,has_link BOOLEAN,skills_is_null BOOLEAN DEFAULT 0,embed_order_is_null BOOLEAN DEFAULT 0,fields TEXT NOT NULL,extras TEXT NOT NULL);
        CREATE TABLE embeds (id INTEGER PRIMARY KEY,view_key TEXT NOT NULL,position INTEGER NOT NULL,slug TEXT,category TEXT,title TEXT,subtitle TEXT,company TEXT,role TEXT,embed_html TEXT,sort_order INTEGER,skills_is_null BOOLEAN DEFAULT 0,fields TEXT NOT NULL,extras TEXT NOT NULL);
        CREATE TABLE portfolio_skill (portfolio_id INTEGER REFERENCES portfolios(id) ON DELETE CASCADE,skill_id INTEGER REFERENCES skills(id) ON DELETE CASCADE,position INTEGER,name TEXT,PRIMARY KEY(portfolio_id,position));
        CREATE TABLE embed_skill (embed_id INTEGER REFERENCES embeds(id) ON DELETE CASCADE,skill_id INTEGER REFERENCES skills(id) ON DELETE CASCADE,position INTEGER,name TEXT,PRIMARY KEY(embed_id,position));
        CREATE TABLE portfolio_embed_order (portfolio_id INTEGER REFERENCES portfolios(id) ON DELETE CASCADE,position INTEGER,embed_slug TEXT,PRIMARY KEY(portfolio_id,position));
        CREATE TABLE skill_embed_order (skill_id INTEGER REFERENCES skills(id) ON DELETE CASCADE,position INTEGER,embed_slug TEXT,PRIMARY KEY(skill_id,position));
    ").unwrap();
    db
}

#[test]
fn portfolio_link_survives_updates_and_can_be_cleared() {
    let mut db = database();
    update_portfolios(
        &mut db,
        &json!({"portfolios":[{"company":"Acme","role":"Engineer","period":"2024","summary":"Work","skills":[]}]}),
    )
    .unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    let key = data["portfolios"][0]["portfolioKey"].clone();
    save_view(
        &mut db,
        &json!({"title":"Project","subtitle":"Details","embedHtml":"<p>project</p>","skills":[],"portfolioKey":key}),
    )
    .unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["views"]["project"]["portfolioKey"], key);
    assert!(
        crate::portfolio_data::company_item(&data, "acme", Some("0")).unwrap()["embedHtml"]
            .as_str()
            .unwrap()
            .contains("project")
    );
    update_portfolios(&mut db, &json!({"portfolios": data["portfolios"]})).unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["portfolios"][0]["portfolioKey"], key);
    assert!(
        crate::portfolio_data::company_item(&data, "acme", Some("0")).unwrap()["embedHtml"]
            .as_str()
            .unwrap()
            .contains("project")
    );
    save_view(&mut db, &json!({"original_slug":"project","title":"Project","subtitle":"Details","embedHtml":"<p>project</p>","skills":[],"portfolioKey":""})).unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert!(
        !crate::portfolio_data::company_item(&data, "acme", Some("0")).unwrap()["embedHtml"]
            .as_str()
            .unwrap()
            .contains("project")
    );
}

#[test]
fn changing_link_moves_embed_to_selected_portfolio() {
    let mut db = database();
    update_portfolios(
        &mut db,
        &json!({"portfolios":[
            {"company":"Acme","role":"Engineer","period":"2024","summary":"Acme work","skills":[]},
            {"company":"Beta","role":"Developer","period":"2025","summary":"Beta work","skills":[]}
        ]}),
    )
    .unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    let acme = &data["portfolios"][0]["portfolioKey"];
    let beta = &data["portfolios"][1]["portfolioKey"];
    save_view(&mut db, &json!({"title":"Project","subtitle":"Details","embedHtml":"<p>linked project</p>","skills":[],"portfolioKey":acme})).unwrap();
    save_view(&mut db, &json!({"original_slug":"project","title":"Project","subtitle":"Details","embedHtml":"<p>linked project</p>","skills":[],"portfolioKey":beta})).unwrap();

    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["views"]["project"]["portfolioKey"], *beta);
    let acme_html = crate::portfolio_data::company_item(&data, "acme", Some("0")).unwrap();
    let beta_html = crate::portfolio_data::company_item(&data, "beta", Some("1")).unwrap();
    assert!(!acme_html["embedHtml"].as_str().unwrap().contains("linked project"));
    assert!(beta_html["embedHtml"].as_str().unwrap().contains("linked project"));
}

#[test]
fn nonexistent_portfolio_link_is_rejected_without_changing_embed() {
    let mut db = database();
    save_view(
        &mut db,
        &json!({"title":"Project","subtitle":"Details","embedHtml":"<p>original</p>","skills":[]}),
    )
    .unwrap();
    let result = save_view(
        &mut db,
        &json!({"original_slug":"project","title":"Project","subtitle":"Details","embedHtml":"<p>modified</p>","skills":[],"portfolioKey":"missing"}),
    );
    assert!(matches!(result, Err(AdminDataError::Invalid(field)) if field == "portfolioKey"));
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["views"]["project"]["embedHtml"], "<p>original</p>");
}

#[test]
fn renaming_skills_preserves_references_and_embed_orders() {
    let mut db = database();
    update_skills(
        &mut db,
        &json!({"used_at_work":[{"name":"Rust","embed_order":["old"]}],"unused":[]}),
    )
    .unwrap();
    update_portfolios(&mut db, &json!({"portfolios":[{"company":"Company","role":"Engineer","period":"2024","summary":"Work","skills":["RUST"],"embed_order":["old"]}]})).unwrap();
    save_view(
        &mut db,
        &json!({"title":"Old","subtitle":"Detail","embedHtml":"<p>Hi</p>","skills":["Rust"]}),
    )
    .unwrap();
    update_skills(
        &mut db,
        &json!({"used_at_work":[{"name":"Rust Lang","original_name":"rust","embed_order":["old"]}],"unused":[]}),
    )
    .unwrap();
    for table in ["portfolio_skill", "embed_skill"] {
        let name: String = db
            .query_row(&format!("SELECT name FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(name, "Rust Lang");
    }
    save_view(
        &mut db,
        &json!({"original_slug":"old","title":"New","subtitle":"Detail","embedHtml":"<p>Hi</p>"}),
    )
    .unwrap();
    for table in ["portfolio_embed_order", "skill_embed_order"] {
        let slug: String = db
            .query_row(&format!("SELECT embed_slug FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(slug, "new");
    }
    let count: i64 = db
        .query_row("SELECT count(*) FROM embed_skill", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn duplicate_view_title_rolls_back_without_changing_existing_embeds() {
    let mut db = database();
    save_view(&mut db, &json!({"title":"First","subtitle":"One","embedHtml":"one"})).unwrap();
    save_view(&mut db, &json!({"title":"Second","subtitle":"Two","embedHtml":"two"})).unwrap();
    assert!(
        save_view(
            &mut db,
            &json!({"original_slug":"second","title":"First","subtitle":"X","embedHtml":"x"})
        )
        .is_err()
    );
    let title: String = db
        .query_row("SELECT title FROM embeds WHERE view_key='second'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(title, "Second");
}

#[test]
fn validation_rejects_missing_or_empty_required_arrays() {
    assert!(validate_portfolios(&json!({"portfolios": []})).is_err());
    assert!(validate_skills(&json!({"used_at_work": []})).is_err());
}

#[test]
fn validation_filters_unvalidated_fields_but_retains_nullable_lists() {
    let data =
        validate_skills(&json!({"used_at_work":[{"name":"Rust","hasLink":true,"embed_order":null}],"unused":[]}))
            .unwrap();
    assert_eq!(
        data,
        json!({"used_at_work":[{"name":"Rust","embed_order":null}],"unused":[]})
    );
}

#[test]
fn title_slug_rejects_collisions_and_empty_titles() {
    assert_eq!(slug("Hello World!"), "hello-world");
    assert_eq!(slug("!!!"), "");
    assert_eq!(slug("Café @ Work"), "cafe-at-work");
    assert_eq!(slug("Alice's Project"), "alices-project");
}

#[test]
fn profile_keeps_last_education_and_allows_clearing_it() {
    let mut db = database();
    let mut profile = json!({
        "name": "Ada", "role": "Engineer", "motto": "Ship", "email": "ada@example.com",
        "educationInstitution": "Udayana University",
        "educationDegree": "Bachelor of Computer Science",
        "educationPeriod": "2014 - 2018"
    });
    update_profile(&mut db, &profile).unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["profile"]["educationInstitution"], "Udayana University");
    assert_eq!(data["profile"]["educationDegree"], "Bachelor of Computer Science");
    assert_eq!(data["profile"]["educationPeriod"], "2014 - 2018");

    for key in ["educationInstitution", "educationDegree", "educationPeriod"] {
        profile[key] = json!("");
    }
    update_profile(&mut db, &profile).unwrap();
    let data = crate::portfolio_data::load_from_connection(&db).unwrap();
    assert_eq!(data["profile"]["educationInstitution"], "");
}
