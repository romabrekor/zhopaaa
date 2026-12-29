use sales_system::{api, config::Config, database, shutdown_signal, telegram, App};
use std::{sync::Arc, time::Duration};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let cfg = Config::from_env()?;
    let db = database::connect(&cfg.database_url).await?;
    let http = reqwest::Client::builder().timeout(Duration::from_secs(90)).build()?;
    let bot = teloxide::Bot::new(&cfg.bot_token);
    let listener = tokio::net::TcpListener::bind(&cfg.bind_addr).await?;
    tracing::info!("listening on {}", cfg.bind_addr);
    let app = Arc::new(App { cfg, db: db.clone(), http, bot });
    let router = api::router(app.clone());
    let server = async { axum::serve(listener, router).with_graceful_shutdown(shutdown_signal()).await };
    let (served, ()) = tokio::join!(server, telegram::run(app));
    db.close().await;
    Ok(served?)
}
