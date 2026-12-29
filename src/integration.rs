use axum::{body::{to_bytes, Body}, http::{Request, StatusCode}};
use sales_system::{api, config::Config, database, App};
use std::sync::Arc;
use tower::ServiceExt;

async fn app(url: &str) -> anyhow::Result<Arc<App>> {
    let cfg = Config {
        ingest_secret: "s".into(), bot_token: "1:test".into(), owner_chat_id: 1,
        openrouter_key: "k".into(), model: "m".into(),
        database_url: url.into(), bind_addr: "127.0.0.1:0".into(),
    };
    // Telegram в тестах направлен в никуда
    let bot = teloxide::Bot::new("1:test").set_api_url("http://127.0.0.1:9".parse()?);
    let db = database::connect(url).await?;
    Ok(Arc::new(App { cfg, db, http: reqwest::Client::new(), bot }))
}

async fn ingest(a: &Arc<App>, secret: &str, body: &str) -> anyhow::Result<StatusCode> {
    let req = Request::post("/ingest")
        .header("content-type", "application/json")
        .header("x-ingest-secret", secret)
        .body(Body::from(body.to_owned()))?;
    Ok(api::router(a.clone()).oneshot(req).await?.status())
}

#[tokio::test]
async fn health() -> anyhow::Result<()> {
    let a = app("sqlite::memory:").await?;
    let res = api::router(a).oneshot(Request::get("/health").body(Body::empty())?).await?;
    assert_eq!(&to_bytes(res.into_body(), 100).await?[..], br#"{"status":"ok"}"#);
    Ok(())
}

#[tokio::test]
async fn rejects_bad_requests() -> anyhow::Result<()> {
    let a = app("sqlite::memory:").await?;
    assert_eq!(ingest(&a, "wrong", r#"{"leads":[]}"#).await?, StatusCode::UNAUTHORIZED);
    assert_eq!(ingest(&a, "s", "{}").await?, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(ingest(&a, "s", r#"{"leads":[]}"#).await?, StatusCode::UNPROCESSABLE_ENTITY);
    Ok(())
}

#[tokio::test]
async fn ingest_dedup_and_restart() -> anyhow::Result<()> {
    let path = std::env::temp_dir().join(format!("sales-test-{}.db", std::process::id()));
    let url = format!("sqlite:{}", path.display());
    let body = r#"{"leads":[{"name":"A","phone":"+79990000000"},{"name":"B","phone":"8 999 000-00-00","rating":4.8,"website":null}]}"#;
    let a = app(&url).await?;
    assert_eq!(ingest(&a, "s", body).await?, StatusCode::OK);
    a.db.close().await;
    let a = app(&url).await?;
    assert_eq!(ingest(&a, "s", body).await?, StatusCode::OK);
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM companies").fetch_one(&a.db).await?;
    assert_eq!(n, 1);
    a.db.close().await;
    std::fs::remove_file(path)?;
    Ok(())
}
