use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum AdminDataError {
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("view not found")]
    NotFound,
}

pub fn open_connection() -> Result<Connection, AdminDataError> {
    let config = laravel::config();
    let source = &config
        .database
        .connections
        .get(&config.database.default)
        .ok_or_else(|| AdminDataError::Invalid("database connection is not configured".into()))?
        .source;
    let url = match source {
        laravel::config::database::Source::Url(url) => url,
        _ => {
            return Err(AdminDataError::Invalid(
                "database connection must use a SQLite URL".into(),
            ));
        }
    };
    let path = url
        .strip_prefix("sqlite://")
        .or_else(|| url.strip_prefix("sqlite:"))
        .ok_or_else(|| AdminDataError::Invalid("DATABASE_URL must use sqlite://".into()))?;
    let path = path.split('?').next().unwrap_or(path);
    if path == ":memory:" {
        return Err(AdminDataError::Invalid(
            "a separate SQLite connection cannot share an in-memory database".into(),
        ));
    }
    let path = std::path::Path::new(path);
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        config.app.base_path.join(path)
    };
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_URI)?;
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    connection.execute_batch("PRAGMA foreign_keys = ON")?;
    Ok(connection)
}

fn invalid(field: &str) -> AdminDataError {
    AdminDataError::Invalid(field.into())
}
fn string_field(
    input: &Value,
    field: &str,
    max: Option<usize>,
    required: bool,
) -> Result<Option<Value>, AdminDataError> {
    match input.get(field) {
        None | Some(Value::Null) if !required => Ok(input.get(field).cloned()),
        Some(Value::String(s)) if (!required || !s.trim().is_empty()) && max.is_none_or(|n| s.chars().count() <= n) => {
            Ok(Some(Value::String(s.clone())))
        }
        _ => Err(invalid(field)),
    }
}
fn strings(input: &Value, field: &str, max: usize) -> Result<Option<Value>, AdminDataError> {
    match input.get(field) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(Value::Null)),
        Some(Value::Array(values))
            if values
                .iter()
                .all(|v| v.as_str().is_some_and(|s| s.chars().count() <= max)) =>
        {
            Ok(Some(Value::Array(values.clone())))
        }
        _ => Err(invalid(field)),
    }
}
fn fields(input: &Value, specs: &[(&str, usize, bool)], lists: &[(&str, usize)]) -> Result<Value, AdminDataError> {
    let mut out = Map::new();
    for &(name, max, required) in specs {
        if let Some(v) = string_field(input, name, Some(max), required)? {
            out.insert(name.into(), v);
        }
    }
    for &(name, max) in lists {
        if let Some(v) = strings(input, name, max)? {
            out.insert(name.into(), v);
        }
    }
    Ok(Value::Object(out))
}
pub fn validate_profile(input: &Value) -> Result<Value, AdminDataError> {
    let value = fields(
        input,
        &[
            ("name", 120, true),
            ("role", 180, true),
            ("motto", 500, true),
            ("email", 180, true),
            // `photo` and `cvUrl` are optional: the dashboard lets an admin save a profile
            // before uploading a photo or setting a CV link.
            ("photo", 255, false),
            ("cvUrl", 255, false),
            ("linkedinUrl", 500, false),
            ("educationInstitution", 180, false),
            ("educationDegree", 180, false),
            ("educationPeriod", 60, false),
        ],
        &[],
    )?;
    let email = value["email"].as_str().unwrap_or_default();
    if email
        .split_once('@')
        .is_none_or(|(a, b)| a.is_empty() || b.is_empty() || b.contains('@') || email.contains(char::is_whitespace))
    {
        return Err(invalid("email"));
    }
    Ok(value)
}
pub fn validate_skills(input: &Value) -> Result<Value, AdminDataError> {
    let mut out = Map::new();
    for group in ["used_at_work", "unused"] {
        let values = input
            .get(group)
            .and_then(Value::as_array)
            .ok_or_else(|| invalid(group))?;
        let mut items = Vec::new();
        for (i, item) in values.iter().enumerate() {
            items.push(
                fields(
                    item,
                    &[("name", 80, true), ("original_name", 80, false), ("slug", 120, false)],
                    &[("embed_order", 180)],
                )
                .map_err(|e| invalid(&format!("{group}.{i}.{e}")))?,
            );
        }
        out.insert(group.into(), Value::Array(items));
    }
    Ok(Value::Object(out))
}
pub fn validate_portfolios(input: &Value) -> Result<Vec<Value>, AdminDataError> {
    let values = input
        .get("portfolios")
        .and_then(Value::as_array)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| invalid("portfolios"))?;
    values
        .iter()
        .enumerate()
        .map(|(i, item)| {
            fields(
                item,
                &[
                    ("company", 120, true),
                    ("role", 120, true),
                    ("period", 80, true),
                    ("summary", 500, true),
                    ("slug", 120, false),
                    ("portfolioKey", 120, false),
                ],
                &[("skills", 80), ("embed_order", 180)],
            )
            .map_err(|e| invalid(&format!("portfolios.{i}.{e}")))
        })
        .collect()
}
pub fn validate_view(input: &Value) -> Result<Value, AdminDataError> {
    let mut v = fields(
        input,
        &[
            ("original_slug", 180, false),
            ("title", 180, true),
            ("subtitle", 300, true),
            ("portfolioKey", 120, false),
        ],
        &[("skills", 80)],
    )?;
    v.as_object_mut().unwrap().insert(
        "embedHtml".into(),
        string_field(input, "embedHtml", None, true)?.unwrap(),
    );
    Ok(v)
}

fn lock(conn: &mut Connection) -> Result<rusqlite::Transaction<'_>, AdminDataError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("UPDATE portfolio_data_lock SET id = 1 WHERE id = 1", [])?;
    Ok(tx)
}
fn metadata(v: &Value, known: &[&str]) -> (String, String) {
    let obj = v.as_object().unwrap();
    let keys: Vec<_> = obj.keys().collect();
    let extras: Map<String, Value> = obj
        .iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    (
        serde_json::to_string(&keys).unwrap(),
        serde_json::to_string(&extras).unwrap(),
    )
}
fn val<'a>(v: &'a Value, name: &str) -> Option<&'a str> {
    v.get(name).and_then(Value::as_str)
}
fn list<'a>(v: &'a Value, name: &str) -> impl Iterator<Item = &'a str> {
    v.get(name)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}
fn null(v: &Value, name: &str) -> bool {
    v.get(name).is_some_and(Value::is_null)
}
fn put_order(tx: &Connection, table: &str, parent: &str, id: i64, v: &Value) -> Result<(), AdminDataError> {
    for (i, item) in list(v, "embed_order").enumerate() {
        tx.execute(
            &format!("INSERT INTO {table} ({parent},position,embed_slug) VALUES (?1,?2,?3)"),
            params![id, i as i64, item],
        )?;
    }
    Ok(())
}
fn skill_id(tx: &Connection, name: &str) -> Result<i64, AdminDataError> {
    let mut q =
        tx.prepare("SELECT id,name FROM skills ORDER BY CASE WHEN skill_group IS NULL THEN 1 ELSE 0 END, position,id")?;
    for row in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (id, old) = row?;
        if old.to_lowercase() == name.to_lowercase() {
            return Ok(id);
        }
    }
    let v = json!({"name":name});
    let (f, e) = metadata(&v, &["name", "slug", "hasLink"]);
    tx.execute(
        "INSERT INTO skills (name,skill_group,position,fields,extras) VALUES (?1,NULL,0,?2,?3)",
        params![name, f, e],
    )?;
    Ok(tx.last_insert_rowid())
}
fn put_relations(tx: &Connection, table: &str, parent: &str, id: i64, v: &Value) -> Result<(), AdminDataError> {
    for (i, name) in list(v, "skills").enumerate() {
        let sid = skill_id(tx, name)?;
        tx.execute(
            &format!("INSERT INTO {table} ({parent},skill_id,position,name) VALUES (?1,?2,?3,?4)"),
            params![id, sid, i as i64, name],
        )?;
    }
    Ok(())
}
fn insert_portfolio(tx: &Connection, v: &Value, position: i64) -> Result<(), AdminDataError> {
    let (f, e) = metadata(
        v,
        &[
            "slug",
            "company",
            "role",
            "period",
            "summary",
            "hasLink",
            "skills",
            "embed_order",
        ],
    );
    tx.execute("INSERT INTO portfolios (position,slug,company,role,period,summary,has_link,skills_is_null,embed_order_is_null,fields,extras) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",params![position,val(v,"slug"),val(v,"company"),val(v,"role"),val(v,"period"),val(v,"summary"),v.get("hasLink").and_then(Value::as_bool),null(v,"skills"),null(v,"embed_order"),f,e])?;
    let id = tx.last_insert_rowid();
    put_relations(tx, "portfolio_skill", "portfolio_id", id, v)?;
    put_order(tx, "portfolio_embed_order", "portfolio_id", id, v)
}
pub fn update_profile(conn: &mut Connection, input: &Value) -> Result<(), AdminDataError> {
    let v = validate_profile(input)?;
    let tx = lock(conn)?;
    let (f, e) = metadata(&v, &["name", "role", "motto", "email", "photo", "cvUrl"]);
    tx.execute("DELETE FROM profiles", [])?;
    tx.execute(
        "INSERT INTO profiles (name,role,motto,email,photo,cv_url,fields,extras) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            val(&v, "name"),
            val(&v, "role"),
            val(&v, "motto"),
            val(&v, "email"),
            val(&v, "photo"),
            val(&v, "cvUrl"),
            f,
            e
        ],
    )?;
    tx.commit()?;
    Ok(())
}
pub fn update_portfolios(conn: &mut Connection, input: &Value) -> Result<(), AdminDataError> {
    let items = validate_portfolios(input)?;
    let tx = lock(conn)?;
    tx.execute("DELETE FROM portfolio_skill", [])?;
    tx.execute("DELETE FROM portfolio_embed_order", [])?;
    tx.execute("DELETE FROM portfolios", [])?;
    for (i, v) in items.iter().enumerate() {
        insert_portfolio(&tx, v, i as i64)?;
    }
    tx.commit()?;
    Ok(())
}
pub fn append_portfolios(conn: &mut Connection, portfolios: &[Value]) -> Result<(), AdminDataError> {
    let tx = lock(conn)?;
    let start: i64 = tx.query_row("SELECT COALESCE(MAX(position)+1,0) FROM portfolios", [], |r| r.get(0))?;
    for (i, v) in portfolios.iter().enumerate() {
        insert_portfolio(&tx, v, start + i as i64)?;
    }
    tx.commit()?;
    Ok(())
}
pub fn update_skills(conn: &mut Connection, input: &Value) -> Result<(), AdminDataError> {
    let v = validate_skills(input)?;
    let tx = lock(conn)?;
    let old_ids: Vec<i64> = {
        let mut q = tx.prepare("SELECT id FROM skills")?;
        q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
    };
    let mut renames = HashMap::new();
    for group in ["used_at_work", "unused"] {
        for (i, item) in v[group].as_array().unwrap().iter().enumerate() {
            let mut item = item.clone();
            let obj = item.as_object_mut().unwrap();
            let old = obj.remove("original_name");
            let name = val(&item, "name").unwrap();
            if let Some(old) = old.and_then(|x| x.as_str().map(str::to_owned))
                && old != name
            {
                renames.insert(old.to_lowercase(), name.to_owned());
            }
            let (f, e) = metadata(&item, &["name", "slug", "hasLink", "embed_order"]);
            tx.execute("INSERT INTO skills (name,slug,skill_group,position,embed_order_is_null,fields,extras) VALUES (?1,?2,?3,?4,?5,?6,?7)",params![name,val(&item,"slug"),group,i as i64,null(&item,"embed_order"),f,e])?;
            put_order(&tx, "skill_embed_order", "skill_id", tx.last_insert_rowid(), &item)?;
        }
    }
    for table in ["portfolio_skill", "embed_skill"] {
        let rows: Vec<(i64, i64, String)> = {
            let mut q = tx.prepare(&format!("SELECT rowid,skill_id,name FROM {table}"))?;
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        for (row, _, name) in rows {
            let name = renames.get(&name.to_lowercase()).unwrap_or(&name);
            let id = {
                let mut q=tx.prepare("SELECT id,name FROM skills WHERE id > ?1 ORDER BY CASE WHEN skill_group IS NULL THEN 1 ELSE 0 END, position,id")?;
                let found = q
                    .query_map([old_ids.iter().copied().max().unwrap_or(0)], |r| {
                        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?
                    .into_iter()
                    .find(|(_, n)| n.to_lowercase() == name.to_lowercase());
                found.map(|(id, _)| id)
            };
            let id = match id {
                Some(id) => id,
                None => {
                    let item = json!({"name":name});
                    let (f, e) = metadata(&item, &["name", "slug", "hasLink"]);
                    tx.execute(
                        "INSERT INTO skills (name,skill_group,position,fields,extras) VALUES (?1,NULL,0,?2,?3)",
                        params![name, f, e],
                    )?;
                    tx.last_insert_rowid()
                }
            };
            tx.execute(
                &format!("UPDATE {table} SET skill_id=?1,name=?2 WHERE rowid=?3"),
                params![id, name, row],
            )?;
        }
    }
    for id in old_ids {
        tx.execute("DELETE FROM skills WHERE id=?1", [id])?;
    }
    tx.commit()?;
    Ok(())
}

pub fn slug(title: &str) -> String {
    let mut result = String::new();
    let mut separator = false;
    for ch in deunicode::deunicode(title).chars().flat_map(char::to_lowercase) {
        if ch == '@' {
            if !result.is_empty() && !result.ends_with('-') {
                result.push('-');
            }
            result.push_str("at");
            separator = true;
        } else if ch.is_ascii_alphanumeric() {
            if separator && !result.is_empty() {
                result.push('-');
            }
            result.push(ch);
            separator = false;
        } else if ch == '-' || ch == '_' || ch.is_whitespace() {
            separator = true;
        }
    }
    result
}
pub fn save_view(conn: &mut Connection, input: &Value) -> Result<(), AdminDataError> {
    let v = validate_view(input)?;
    let key = slug(val(&v, "title").unwrap());
    let original = val(&v, "original_slug");
    let tx = lock(conn)?;
    let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM embeds WHERE view_key=?1)", [&key], |r| {
        r.get(0)
    })?;
    if key.is_empty() || (exists && original != Some(key.as_str())) {
        return Err(invalid("title"));
    }
    let existing = if let Some(original) = original {
        Some(
            tx.query_row(
                "SELECT id,fields,extras FROM embeds WHERE view_key=?1",
                [original],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
            )
            .optional()?
            .ok_or(AdminDataError::NotFound)?,
        )
    } else {
        None
    };
    if let Some(portfolio_key) = val(&v, "portfolioKey").filter(|key| !key.is_empty()) {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM portfolios WHERE COALESCE(json_extract(extras, '$.portfolioKey'), 'portfolio-' || id) = ?1)",
            [portfolio_key],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(invalid("portfolioKey"));
        }
    }
    if let Some((id, old_fields, extras)) = existing {
        let mut extras: Value = serde_json::from_str(&extras).map_err(|e| invalid(&e.to_string()))?;
        if extras.as_array().is_some_and(Vec::is_empty) {
            extras = json!({});
        }
        if let Some(portfolio_key) = v.get("portfolioKey") {
            extras["portfolioKey"] = portfolio_key.clone();
        }
        let mut names: Vec<String> = serde_json::from_str(&old_fields).map_err(|e| invalid(&e.to_string()))?;
        for name in ["title", "subtitle", "embedHtml", "slug"] {
            if !names.iter().any(|n| n == name) {
                names.push(name.into());
            }
        }
        if v.get("skills").is_some() && !names.iter().any(|n| n == "skills") {
            names.push("skills".into());
        }
        tx.execute("UPDATE embeds SET view_key=?1,slug=?1,title=?2,subtitle=?3,embed_html=?4,skills_is_null=CASE WHEN ?5 THEN ?6 ELSE skills_is_null END,fields=?7,extras=?8 WHERE id=?9",params![key,val(&v,"title"),val(&v,"subtitle"),val(&v,"embedHtml"),v.get("skills").is_some(),null(&v,"skills"),serde_json::to_string(&names).unwrap(),serde_json::to_string(&extras).unwrap(),id])?;
        if v.get("skills").is_some() {
            tx.execute("DELETE FROM embed_skill WHERE embed_id=?1", [id])?;
            put_relations(&tx, "embed_skill", "embed_id", id, &v)?;
        }
        if let Some(old) = original
            && old != key
        {
            for table in ["skill_embed_order", "portfolio_embed_order"] {
                tx.execute(
                    &format!("UPDATE {table} SET embed_slug=?1 WHERE embed_slug=?2"),
                    params![key, old],
                )?;
            }
        }
    } else {
        let mut item = v.clone();
        item.as_object_mut().unwrap().remove("original_slug");
        item.as_object_mut().unwrap().insert("slug".into(), json!(key));
        let (f, e) = metadata(
            &item,
            &[
                "slug",
                "category",
                "title",
                "subtitle",
                "company",
                "role",
                "embedHtml",
                "order",
                "skills",
            ],
        );
        tx.execute("INSERT INTO embeds (view_key,position,slug,title,subtitle,embed_html,skills_is_null,fields,extras) VALUES (?1,(SELECT COALESCE(MAX(position)+1,0) FROM embeds),?1,?2,?3,?4,?5,?6,?7)",params![key,val(&item,"title"),val(&item,"subtitle"),val(&item,"embedHtml"),null(&item,"skills"),f,e])?;
        put_relations(&tx, "embed_skill", "embed_id", tx.last_insert_rowid(), &item)?;
    }
    tx.commit()?;
    Ok(())
}
pub fn delete_view(conn: &mut Connection, slug: &str) -> Result<(), AdminDataError> {
    let tx = lock(conn)?;
    tx.execute("DELETE FROM embeds WHERE view_key=?1", [slug])?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
#[path = "admin_data_tests.rs"]
mod tests;
