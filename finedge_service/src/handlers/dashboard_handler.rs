use axum::{response::Json, extract::State};
use serde_json::json;
use std::sync::Arc;

use crate::handlers::auth_handler::AppState;
use sqlx::Row;

pub async fn spending(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    // Sum expenses by month for the last 6 months (expects date in YYYY-MM-DD)
    if let Some(pool) = state.db.as_ref() {
        let rows = sqlx::query("SELECT to_char(to_date(date, 'YYYY-MM-DD'), 'Mon') as month, SUM(amount) as total FROM expenses WHERE date IS NOT NULL AND to_date(date, 'YYYY-MM-DD') >= (current_date - interval '6 months') GROUP BY month ORDER BY min(to_date(date, 'YYYY-MM-DD')) DESC")
            .fetch_all(pool)
            .await
            .unwrap_or_default();

        let mut data = vec![];
        for r in rows {
            let month: Option<&str> = r.try_get("month").ok();
            let total: Option<f64> = r.try_get("total").ok();
            if let (Some(m), Some(t)) = (month, total) {
                data.push(json!({ "name": m, "amount": t }));
            }
        }
        return Json(json!(data));
    }
    Json(json!([]))
}

pub async fn categories(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    // Aggregate expenses by category
    if let Some(pool) = state.db.as_ref() {
        let rows = sqlx::query("SELECT COALESCE(category, 'Uncategorized') as category, SUM(amount) as total FROM expenses GROUP BY category ORDER BY total DESC LIMIT 10")
            .fetch_all(pool)
            .await
            .unwrap_or_default();

        let mut data = vec![];
        for r in rows {
            let cat: Option<&str> = r.try_get("category").ok();
            let total: Option<f64> = r.try_get("total").ok();
            if let (Some(c), Some(t)) = (cat, total) {
                data.push(json!({ "name": c, "value": t }));
            }
        }
        return Json(json!(data));
    }
    Json(json!([]))
}

pub async fn transactions(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    // Recent transactions: combine expenses (negative) and invoices (positive)
    if let Some(pool) = state.db.as_ref() {
        let rows = sqlx::query("SELECT id, description, amount, date, category FROM expenses UNION ALL SELECT id, NULL as description, amount, due_date as date, 'Invoice' as category FROM invoices ORDER BY date DESC NULLS LAST LIMIT 20")
            .fetch_all(pool)
            .await
            .unwrap_or_default();

        let mut data = vec![];
        for r in rows {
            let id: Option<i64> = r.try_get("id").ok();
            let desc: Option<&str> = r.try_get("description").ok();
            let amount: Option<f64> = r.try_get("amount").ok();
            let date: Option<&str> = r.try_get("date").ok();
            let category: Option<&str> = r.try_get("category").ok();
            if let (Some(i), Some(a)) = (id, amount) {
                data.push(json!({
                    "id": i,
                    "description": desc.unwrap_or(""),
                    "amount": a,
                    "date": date.unwrap_or(""),
                    "category": category.unwrap_or("")
                }));
            }
        }
        return Json(json!(data));
    }
    Json(json!([]))
}
