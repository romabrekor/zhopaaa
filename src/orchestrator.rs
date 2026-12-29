use crate::{agents::sales, ai, database as dbx, App};
use anyhow::{bail, ensure, Context, Result};

pub async fn offer(app: &App, id: i64) -> Result<String> {
    let c = dbx::company(&app.db, id).await?;
    ensure!(matches!(c.status.as_str(), "new" | "offer_draft"), "статус {} не позволяет", c.status);
    let text = ai::complete(app, sales::SYSTEM, &sales::prompt(&c)).await?;
    let mid = sqlx::query("INSERT INTO messages (company_id,text) VALUES (?,?)")
        .bind(id).bind(&text).execute(&app.db).await?.last_insert_rowid();
    dbx::set_status(&app.db, id, "offer_draft").await?;
    Ok(format!("{text}\n\nОдобрить: /approve {mid}"))
}

pub async fn approve(app: &App, mid: i64) -> Result<String> {
    let (cid, text): (i64, String) = sqlx::query_as(
        "SELECT company_id,text FROM messages m WHERE id=? AND id=(SELECT MAX(id) FROM messages WHERE company_id=m.company_id)")
        .bind(mid).fetch_optional(&app.db).await?.context("нет такого актуального черновика")?;
    let c = dbx::company(&app.db, cid).await?;
    ensure!(c.status == "offer_draft", "статус {} не позволяет", c.status);
    sqlx::query("UPDATE messages SET approved=1 WHERE id=?").bind(mid).execute(&app.db).await?;
    dbx::set_status(&app.db, cid, "approved").await?;
    Ok(format!("Одобрено. Отправьте вручную на {}:\n\n{text}\n\nЗатем: /status {cid} contacted",
        c.phone.unwrap_or_default()))
}

pub async fn change_status(app: &App, id: i64, to: &str) -> Result<String> {
    let from = dbx::company(&app.db, id).await?.status;
    let ok = match to {
        "contacted" => from == "approved",
        "replied" => from == "contacted",
        "order" => from == "contacted" || from == "replied",
        "declined" => true,
        _ => bail!("статусы: contacted, replied, order, declined"),
    };
    ensure!(ok, "переход {from} → {to} запрещён");
    dbx::set_status(&app.db, id, to).await?;
    Ok(format!("#{id}: {to}"))
}

pub async fn reject(app: &App, mid: i64) -> Result<String> {
    let (cid,): (i64,) = sqlx::query_as("SELECT company_id FROM messages WHERE id=?")
        .bind(mid).fetch_optional(&app.db).await?.context("черновик не найден")?;
    let c = dbx::company(&app.db, cid).await?;
    ensure!(c.status == "offer_draft", "статус {} не позволяет", c.status);
    dbx::set_status(&app.db, cid, "new").await?;
    Ok(format!("Отклонено. Новый вариант: /offer {cid}"))
}
