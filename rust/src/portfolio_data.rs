use laravel::config::database::Source;
use laravel::str::Str;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Result as SqlResult};
use serde_json::{Map, Value, json};
use std::path::Path;

pub fn load() -> laravel::Result<Value> {
    let config = laravel::config();
    let database = &config.database;
    let connection = database
        .connections
        .get(&database.default)
        .ok_or_else(|| std::io::Error::other("Database connection is not configured"))?;
    let path = match &connection.source {
        Source::Url(url) => {
            let path = url
                .strip_prefix("sqlite://")
                .or_else(|| url.strip_prefix("sqlite:"))
                .ok_or_else(|| std::io::Error::other("Portfolio data requires SQLite"))?;
            path.split('?').next().unwrap_or(path).to_owned()
        }
        Source::Sqlite(options) => {
            if options.in_memory {
                ":memory:".to_string()
            } else {
                options.filename.to_string_lossy().into_owned()
            }
        }
        _ => return Err(std::io::Error::other("Portfolio data requires SQLite").into()),
    };
    let connection = if path == ":memory:" {
        Connection::open_in_memory()?
    } else {
        let path = Path::new(&path);
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            config.app.base_path.join(path)
        };
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?
    };
    Ok(load_from_connection(&connection)?)
}

fn decode(
    row: &rusqlite::Row<'_>,
    fields_index: usize,
    extras_index: usize,
    columns: &[(&str, usize, bool)],
) -> SqlResult<(Map<String, Value>, Vec<String>)> {
    let parse = |index| -> SqlResult<Value> {
        let text: String = row.get(index)?;
        serde_json::from_str(&text)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(index, rusqlite::types::Type::Text, Box::new(e)))
    };
    let fields_value = parse(fields_index)?;
    let fields: Vec<String> = serde_json::from_value(fields_value).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(fields_index, rusqlite::types::Type::Text, Box::new(e))
    })?;
    let extras = parse(extras_index)?;
    let mut item = if extras.as_array().is_some_and(Vec::is_empty) {
        Map::new()
    } else {
        extras.as_object().cloned().ok_or_else(|| {
            rusqlite::Error::InvalidColumnType(extras_index, "extras".into(), rusqlite::types::Type::Text)
        })?
    };
    for &(name, index, boolean) in columns {
        if fields.iter().any(|field| field == name) {
            let value = if boolean {
                row.get::<_, Option<bool>>(index)?
                    .map(Value::Bool)
                    .unwrap_or(Value::Null)
            } else if name == "order" {
                row.get::<_, Option<i64>>(index)?
                    .map(Value::from)
                    .unwrap_or(Value::Null)
            } else {
                row.get::<_, Option<String>>(index)?
                    .map(Value::String)
                    .unwrap_or(Value::Null)
            };
            item.insert(name.into(), value);
        }
    }
    Ok((item, fields))
}

fn restore_list(
    db: &Connection,
    item: &mut Map<String, Value>,
    fields: &[String],
    key: &str,
    is_null: bool,
    sql: &str,
    id: i64,
) -> SqlResult<()> {
    if fields.iter().any(|field| field == key) {
        let value = if is_null {
            Value::Null
        } else {
            let mut statement = db.prepare(sql)?;
            let values = statement
                .query_map([id], |row| row.get::<_, String>(0))?
                .collect::<SqlResult<Vec<_>>>()?;
            json!(values)
        };
        item.insert(key.into(), value);
    }
    Ok(())
}

pub fn load_from_connection(db: &Connection) -> SqlResult<Value> {
    let profile = db
        .query_row(
            "SELECT name, role, motto, email, photo, cv_url, fields, extras FROM profiles ORDER BY id LIMIT 1",
            [],
            |row| {
                decode(
                    row,
                    6,
                    7,
                    &[
                        ("name", 0, false),
                        ("role", 1, false),
                        ("motto", 2, false),
                        ("email", 3, false),
                        ("photo", 4, false),
                        ("cvUrl", 5, false),
                    ],
                )
                .map(|(item, _)| Value::Object(item))
            },
        )
        .optional()?
        .unwrap_or_else(|| json!({"name":"","role":"","motto":"","email":"","photo":"","cvUrl":"","linkedinUrl":"","educationInstitution":"","educationDegree":"","educationPeriod":""}));
    let mut skills = json!({"used_at_work": [], "unused": []});
    let mut statement = db.prepare("SELECT id,name,slug,has_link,skill_group,embed_order_is_null,fields,extras FROM skills WHERE skill_group IS NOT NULL ORDER BY position,id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let group: String = row.get(4)?;
        let (mut item, fields) = decode(
            row,
            6,
            7,
            &[("name", 1, false), ("slug", 2, false), ("hasLink", 3, true)],
        )?;
        restore_list(
            db,
            &mut item,
            &fields,
            "embed_order",
            row.get(5)?,
            "SELECT embed_slug FROM skill_embed_order WHERE skill_id=? ORDER BY position",
            id,
        )?;
        if let Some(group) = skills.get_mut(&group).and_then(Value::as_array_mut) {
            group.push(Value::Object(item));
        }
    }
    let mut portfolios = Vec::new();
    let mut statement = db.prepare("SELECT id,slug,company,role,period,summary,has_link,skills_is_null,embed_order_is_null,fields,extras FROM portfolios ORDER BY position,id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let (mut item, fields) = decode(
            row,
            9,
            10,
            &[
                ("slug", 1, false),
                ("company", 2, false),
                ("role", 3, false),
                ("period", 4, false),
                ("summary", 5, false),
                ("hasLink", 6, true),
            ],
        )?;
        item.entry("portfolioKey")
            .or_insert_with(|| json!(format!("portfolio-{id}")));
        restore_list(
            db,
            &mut item,
            &fields,
            "skills",
            row.get(7)?,
            "SELECT name FROM portfolio_skill WHERE portfolio_id=? ORDER BY position",
            id,
        )?;
        restore_list(
            db,
            &mut item,
            &fields,
            "embed_order",
            row.get(8)?,
            "SELECT embed_slug FROM portfolio_embed_order WHERE portfolio_id=? ORDER BY position",
            id,
        )?;
        portfolios.push(Value::Object(item));
    }
    let mut views = Map::new();
    let mut view_order = Vec::new();
    let mut statement = db.prepare("SELECT id,view_key,slug,category,title,subtitle,company,role,embed_html,sort_order,skills_is_null,fields,extras FROM embeds ORDER BY position,id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let key: String = row.get(1)?;
        let (mut item, fields) = decode(
            row,
            11,
            12,
            &[
                ("slug", 2, false),
                ("category", 3, false),
                ("title", 4, false),
                ("subtitle", 5, false),
                ("company", 6, false),
                ("role", 7, false),
                ("embedHtml", 8, false),
                ("order", 9, false),
            ],
        )?;
        restore_list(
            db,
            &mut item,
            &fields,
            "skills",
            row.get(10)?,
            "SELECT name FROM embed_skill WHERE embed_id=? ORDER BY position",
            id,
        )?;
        if !views.contains_key(&key) {
            view_order.push(key.clone());
        }
        views.insert(key, Value::Object(item));
    }
    Ok(json!({"profile":profile,"skills":skills,"portfolios":portfolios,"views":views,"_view_order":view_order}))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}
fn strings(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}
fn slug(value: &str) -> String {
    value.slug()
}
fn relevant(data: &Value, targets: &[String], order: &[String], portfolio_key: Option<&str>) -> Vec<Value> {
    let mut result = Vec::new();
    for key in strings(data, "_view_order") {
        let view = &data["views"][&key];
        let linked = text(view, "portfolioKey");
        let matches = match portfolio_key {
            Some(portfolio_key) => !linked.is_empty() && linked == portfolio_key,
            None => strings(view, "skills")
                .iter()
                .any(|skill| targets.iter().any(|target| skill.eq_ignore_ascii_case(target))),
        };
        if matches {
            let mut view = view.clone();
            view["slug"] = json!(key);
            result.push(view);
        }
    }
    result.sort_by_key(|view| view.get("order").and_then(Value::as_i64).unwrap_or(0));
    result.sort_by_key(|view| {
        order
            .iter()
            .rposition(|key| key == text(view, "slug"))
            .unwrap_or(usize::MAX)
    });
    result
}
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}
fn combine(embeds: &[Value]) -> String {
    if embeds.len() == 1 {
        return text(&embeds[0], "embedHtml").to_string();
    }
    embeds.iter().map(|embed| format!("<section class=\"mb-8 border-b border-[var(--ds-hairline)] pb-6 last:mb-0 last:border-b-0 last:pb-0\"><h2 class=\"font-display mb-3 text-[24px] text-[var(--ds-ink-strong)]\">{}</h2>{}</section>", escape(text(embed,"title")), text(embed,"embedHtml"))).collect::<Vec<_>>().join("\n")
}

pub fn home_data(mut data: Value) -> Value {
    for group in ["used_at_work", "unused"] {
        let entries = data["skills"][group].as_array().cloned().unwrap_or_default();
        for (index, skill) in entries.iter().enumerate() {
            let name = text(skill, "name");
            let key = if text(skill, "slug").is_empty() {
                slug(name)
            } else {
                text(skill, "slug").to_owned()
            };
            let has_link = !relevant(&data, &[name.to_owned()], &[], None).is_empty();
            data["skills"][group][index]["slug"] = json!(key);
            data["skills"][group][index]["hasLink"] = json!(has_link);
        }
    }
    data
}

pub fn skill_item(data: &Value, key: &str) -> Option<Value> {
    let skill = ["used_at_work", "unused"]
        .iter()
        .flat_map(|group| data["skills"][group].as_array().into_iter().flatten())
        .find(|item| text(item, "slug") == key || slug(text(item, "name")) == key);
    if skill.is_none()
        && let Some(view) = data["views"].get(key)
    {
        return Some(json!({
            "slug": key,
            "category": "Skill",
            "title": text(view, "title"),
            "subtitle": text(view, "subtitle"),
            "company": null,
            "role": null,
            "skills": view.get("skills").cloned().unwrap_or_else(|| json!([])),
            "embedHtml": text(view, "embedHtml"),
        }));
    }
    let mut targets = vec![key.to_string()];
    if let Some(name) = skill
        .map(|s| text(s, "name"))
        .filter(|name| !name.is_empty() && *name != "0")
    {
        targets.push(name.to_string());
    }
    targets.retain(|target| !target.is_empty() && target != "0");
    let embeds = relevant(
        data,
        &targets,
        &skill.map(|s| strings(s, "embed_order")).unwrap_or_default(),
        None,
    );
    if skill.is_none() && embeds.is_empty() {
        return None;
    }
    let fallback = key
        .replace('-', " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ");
    let name = skill.map(|s| text(s, "name")).unwrap_or(&fallback);
    Some(
        json!({"slug":key,"category":"Skill","title":name,"subtitle":format!("Combined projects relevant to {}.", skill.map(|s| text(s,"name")).unwrap_or(key)),"company":null,"role":null,"skills":targets,"embedHtml":combine(&embeds)}),
    )
}

pub fn company_item(data: &Value, key: &str, entry: Option<&str>) -> Option<Value> {
    let portfolios = data["portfolios"].as_array()?;
    let matches = |item: &&Value| text(item, "slug") == key || slug(text(item, "company")) == key;
    let portfolio = if let Some(entry) = entry {
        let index = entry.parse::<usize>().ok()?;
        let item = portfolios.get(index)?;
        if !matches(&item) {
            return None;
        }
        item
    } else {
        portfolios
            .iter()
            .find(|item| !key.is_empty() && text(item, "slug") == key)
            .or_else(|| portfolios.iter().find(|item| slug(text(item, "company")) == key))?
    };
    let targets: Vec<String> = strings(portfolio, "skills")
        .into_iter()
        .filter(|s| !s.is_empty() && s != "0")
        .collect();
    let html = combine(&relevant(
        data,
        &targets,
        &strings(portfolio, "embed_order"),
        Some(text(portfolio, "portfolioKey")),
    ));
    let name = text(portfolio, "company");
    Some(
        json!({"slug":key,"category":"Company","title":if name.is_empty(){key}else{name},"subtitle":format!("{} · {}",text(portfolio,"role"),text(portfolio,"period")),"company":name,"role":text(portfolio,"role"),"skills":targets,"embedHtml":if html.is_empty(){format!("<div class=\"embed-article\"><p>{}</p></div>",escape(text(portfolio,"summary")))}else{html}}),
    )
}
