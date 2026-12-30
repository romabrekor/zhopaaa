use crate::{agents::analyst, models::{Company, Lead}};
use anyhow::{Context, Result};
use sqlx::{sqlite::{SqliteConnectOptions, SqlitePoolOptions}, SqlitePool};
use std::str::FromStr;

pub async fn connect(url: &str) -> Result<SqlitePool> {
    let path = url.trim_start_matches("sqlite:").trim_start_matches("//");
    let path = path.split('?').next().unwrap_or(path);
    if let Some(dir) = std::path::Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).with_context(|| format!("не могу создать папку {}", dir.display()))?;
        }
    }
    let opts = SqliteConnectOptions::from_str(url)?.create_if_missing(true).foreign_keys(true);
    let db = SqlitePoolOptions::new().connect_with(opts).await?;
    sqlx::migrate!().run(&db).await?;
    Ok(db)
}

/// false = дубликат.
pub async fn insert_lead(db: &SqlitePool, l: &Lead) -> Result<bool> {
    let phone = analyst::normalize_phone(&l.phone);
    let key = phone.clone().unwrap_or_else(|| format!("{}|{}", l.name, l.address).to_lowercase());
    let (score, ok) = analyst::analyze(l);
    let r = sqlx::query(
        "INSERT INTO companies (dedup_key,name,phone,address,rating,reviews,website,card_url,city,niche,description,source_status,score,status) \
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?) ON CONFLICT(dedup_key) DO NOTHING")
        .bind(key).bind(&l.name).bind(phone).bind(&l.address).bind(&l.rating).bind(&l.reviews)
        .bind(&l.website).bind(&l.card_url).bind(&l.city).bind(&l.niche).bind(&l.description)
        .bind(&l.status).bind(score).bind(if ok { "new" } else { "rejected" })
        .execute(db).await?;
    let added = r.rows_affected() == 1;
    if !added {
        tracing::info!("dedup: skipped '{}'", l.name);
    }
    Ok(added)
}

pub async fn company(db: &SqlitePool, id: i64) -> Result<Company> {
    sqlx::query_as("SELECT * FROM companies WHERE id=?").bind(id)
        .fetch_optional(db).await?.context("компания не найдена")
}

pub async fn new_leads(db: &SqlitePool) -> Result<Vec<Company>> {
    Ok(sqlx::query_as("SELECT * FROM companies WHERE status='new' ORDER BY score DESC, id LIMIT 10")
        .fetch_all(db).await?)
}

pub async fn set_status(db: &SqlitePool, id: i64, status: &str) -> Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query("UPDATE companies SET status=? WHERE id=?").bind(status).bind(id).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO history (company_id,action) VALUES (?,?)").bind(id).bind(status).execute(&mut *tx).await?;
    if status == "order" {
        sqlx::query("INSERT OR IGNORE INTO orders (company_id,price_rub) VALUES (?,10000)").bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn log_error(db: &SqlitePool, text: &str) {
    if let Err(e) = sqlx::query("INSERT INTO errors (text) VALUES (?)").bind(text).execute(db).await {
        tracing::error!("error log: {e}");
    }
}

pub async fn recent_errors(db: &SqlitePool) -> Result<Vec<(String, String)>> {
    Ok(sqlx::query_as("SELECT created_at,substr(text,1,300) FROM errors ORDER BY id DESC LIMIT 10")
        .fetch_all(db).await?)
}

pub async fn orders(db: &SqlitePool) -> Result<Vec<(i64, String, i64)>> {
    Ok(sqlx::query_as("SELECT c.id,c.name,o.price_rub FROM orders o JOIN companies c ON c.id=o.company_id ORDER BY o.id DESC LIMIT 20")
        .fetch_all(db).await?)
}
