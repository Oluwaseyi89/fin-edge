use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Expense {
    pub id: i64,
    pub description: String,
    pub amount: f64,
    pub date: String,
    pub category: String,
    pub vendor_id: Option<i64>,
    pub company_id: Option<i64>,
}
