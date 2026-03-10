use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Notification {
    pub id: i64,
    pub user_id: Option<i64>,
    pub message: String,
    pub read: bool,
    pub created_at: Option<String>,
}
