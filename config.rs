use anyhow::{ensure, Context, Result};
use std::env;

pub struct Config {
    pub ingest_secret: String,
    pub bot_token: String,
    pub owner_chat_id: i64,
    pub openrouter_key: String,
    pub model: String,
    pub database_url: String,
    pub bind_addr: String,
}

fn req(k: &str) -> Result<String> {
    let v = env::var(k).unwrap_or_default().trim().to_string();
    ensure!(!v.is_empty(), "Нет настройки {k}. Добавь в переменные (или в .env) строку: {k}=значение");
    Ok(v)
}

// BIND_ADDR не задан: берём PORT от хостинга
fn bind_addr() -> String {
    let port = env::var("PORT").unwrap_or_else(|_| "8000".into());
    match env::var("BIND_ADDR") {
        Ok(a) if !a.trim().is_empty() => a.trim().replace("${PORT}", &port).replace("$PORT", &port),
        _ => format!("0.0.0.0:{port}"),
    }
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            ingest_secret: req("INGEST_SECRET")?,
            bot_token: req("TELEGRAM_BOT_TOKEN")?,
            owner_chat_id: req("OWNER_CHAT_ID")?.parse().context("OWNER_CHAT_ID должен быть числом, например OWNER_CHAT_ID=123456789")?,
            // fail fast: все ключи обязательны
            openrouter_key: req("OPENROUTER_API_KEY")?,
            model: req("OPENROUTER_MODEL")?,
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:/app/data/sales.db".into()),
            bind_addr: bind_addr(),
        })
    }
}
