use crate::{database, models::IngestRequest, App};
use axum::{extract::State, http::{HeaderMap, StatusCode}, routing::{get, post}, Json, Router};
use serde_json::{json, Value};
use std::sync::Arc;
use teloxide::prelude::*;

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/health", get(|| async { Json(json!({"status": "ok"})) }))
        .route("/ingest", post(ingest))
        .with_state(app)
}

async fn ingest(State(app): State<Arc<App>>, headers: HeaderMap, Json(req): Json<IngestRequest>)
    -> Result<Json<Value>, StatusCode> {
    let secret = headers.get("x-ingest-secret").and_then(|v| v.to_str().ok());
    if secret != Some(app.cfg.ingest_secret.as_str()) {
        tracing::warn!("ingest: bad secret");
        return Err(StatusCode::UNAUTHORIZED);
    }
    if req.leads.is_empty() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (mut added, mut skipped) = (0, 0);
    for lead in &req.leads {
        if lead.name.trim().is_empty() {
            skipped += 1;
            continue;
        }
        match database::insert_lead(&app.db, lead).await {
            Ok(true) => added += 1,
            Ok(false) => skipped += 1,
            Err(e) => {
                tracing::error!("ingest: {e:#}");
                database::log_error(&app.db, &format!("ingest: {e}")).await;
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
        }
    }
    tracing::info!("ingest: added={added} skipped={skipped}");
    if added > 0 {
        let app = app.clone();
        tokio::spawn(async move {
            let note = format!("Загружено лидов: {added}. /new");
            if let Err(e) = app.bot.send_message(ChatId(app.cfg.owner_chat_id), note).await {
                tracing::warn!("telegram notification: {e}");
            }
        });
    }
    Ok(Json(json!({"added": added, "skipped": skipped})))
}
