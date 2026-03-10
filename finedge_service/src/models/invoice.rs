use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Invoice {
    pub id: i64,
    pub vendor_id: Option<i64>,
    pub amount: f64,
    pub due_date: Option<String>,
    pub status: Option<String>,
    pub company_id: Option<i64>,
}
