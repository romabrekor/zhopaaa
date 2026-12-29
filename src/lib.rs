pub mod ai;
pub mod api;
pub mod config;
pub mod database;
pub mod models;
pub mod orchestrator;
pub mod telegram;
pub mod agents {
    pub mod analyst;
    pub mod sales;
}

pub struct App {
    pub cfg: config::Config,
    pub db: sqlx::SqlitePool,
    pub http: reqwest::Client,
    pub bot: teloxide::Bot,
}

pub async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!("ctrl-c handler: {e}");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(e) => {
                tracing::error!("sigterm handler: {e}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}
