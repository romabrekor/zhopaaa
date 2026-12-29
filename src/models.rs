use serde::Deserialize;

#[derive(Deserialize)]
pub struct IngestRequest {
    pub leads: Vec<Lead>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Lead {
    #[serde(deserialize_with = "text")]
    pub name: String,
    #[serde(deserialize_with = "text")]
    pub phone: String,
    #[serde(deserialize_with = "text")]
    pub address: String,
    #[serde(deserialize_with = "text")]
    pub rating: String,
    #[serde(deserialize_with = "text")]
    pub reviews: String,
    #[serde(deserialize_with = "text")]
    pub website: String,
    #[serde(deserialize_with = "text")]
    pub card_url: String,
    #[serde(deserialize_with = "text")]
    pub city: String,
    #[serde(deserialize_with = "text")]
    pub niche: String,
    #[serde(deserialize_with = "text")]
    pub description: String,
    #[serde(deserialize_with = "text")]
    pub status: String,
}

#[derive(sqlx::FromRow)]
pub struct Company {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub address: String,
    pub rating: String,
    pub reviews: String,
    pub website: String,
    pub card_url: String,
    pub city: String,
    pub niche: String,
    pub description: String,
    pub score: i64,
    pub status: String,
}

// парсер может прислать число или null вместо строки
fn text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => s,
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    })
}
