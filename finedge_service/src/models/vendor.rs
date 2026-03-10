use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Vendor {
    pub id: i64,
    pub name: String,
    pub contact: Option<String>,
    pub company_id: Option<i64>,
}
