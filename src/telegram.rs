use crate::{database as dbx, orchestrator, shutdown_signal, App};
use anyhow::Result;
use std::sync::Arc;
use teloxide::{dptree, prelude::*, requests::ResponseResult};

const HELP: &str = "/new — новые лиды\n/view ID\n/offer ID — черновик\n/approve ID_сообщения\n/reject ID_сообщения\n/orders\n/errors\n/status ID contacted|replied|order|declined";

async fn handle(app: &App, text: &str) -> Result<String> {
    let a: Vec<&str> = text.split_whitespace().collect();
    Ok(match a.as_slice() {
        ["/new"] => {
            let list: Vec<String> = dbx::new_leads(&app.db).await?.iter()
                .map(|c| format!("#{} {} ({}) — {}", c.id, c.name, c.city, c.score)).collect();
            if list.is_empty() { "Новых лидов нет".into() } else { list.join("\n") }
        }
        ["/view", id] => {
            let c = dbx::company(&app.db, id.parse()?).await?;
            format!("#{} {}\n{} / {}\n{}, {}\nРейтинг {} ({})\nСайт: {}\n{}\n{}\nОценка {}, статус {}",
                c.id, c.name, c.niche, c.city, c.phone.unwrap_or_default(), c.address, c.rating,
                c.reviews, c.website, c.description.chars().take(1000).collect::<String>(),
                c.card_url, c.score, c.status)
        }
        ["/offer", id] => orchestrator::offer(app, id.parse()?).await?,
        ["/approve", id] => orchestrator::approve(app, id.parse()?).await?,
        ["/reject", id] => orchestrator::reject(app, id.parse()?).await?,
        ["/orders"] => {
            let list: Vec<String> = dbx::orders(&app.db).await?.iter()
                .map(|(id, name, price)| format!("#{id} {name} — {price} ₽")).collect();
            if list.is_empty() { "Заказов нет".into() } else { list.join("\n") }
        }
        ["/errors"] => {
            let list: Vec<String> = dbx::recent_errors(&app.db).await?.iter()
                .map(|(at, text)| format!("{at} {text}")).collect();
            if list.is_empty() { "Ошибок нет".into() } else { list.join("\n") }
        }
        ["/status", id, s] => orchestrator::change_status(app, id.parse()?, s).await?,
        _ => HELP.into(),
    })
}

async fn on_message(bot: Bot, msg: Message, app: Arc<App>) -> ResponseResult<()> {
    // только владелец
    if msg.chat.id.0 != app.cfg.owner_chat_id {
        tracing::warn!("message from foreign chat {}", msg.chat.id);
        return Ok(());
    }
    if let Some(text) = msg.text() {
        tracing::info!("command: {}", text.split_whitespace().next().unwrap_or(""));
        let reply = match handle(&app, text).await {
            Ok(r) => r,
            Err(e) => {
                tracing::error!("command failed: {e:#}");
                dbx::log_error(&app.db, &e.to_string()).await;
                format!("Ошибка: {e}")
            }
        };
        bot.send_message(msg.chat.id, reply).await?;
    }
    Ok(())
}

pub async fn run(app: Arc<App>) {
    let mut dispatcher = Dispatcher::builder(app.bot.clone(), Update::filter_message().endpoint(on_message))
        .dependencies(dptree::deps![app])
        .build();
    let token = dispatcher.shutdown_token();
    tokio::spawn(async move {
        shutdown_signal().await;
        match token.shutdown() {
            Ok(done) => done.await,
            Err(e) => tracing::warn!("telegram shutdown: {e}"),
        }
    });
    dispatcher.dispatch().await;
}
