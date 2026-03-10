use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Budget {
    pub id: i64,
    pub name: String,
    pub amount: f64,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub company_id: Option<i64>,
}
