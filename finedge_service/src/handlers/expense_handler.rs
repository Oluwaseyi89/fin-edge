use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::expense_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct ExpensePayload {
    pub description: String,
    pub amount: f64,
    pub date: Option<String>,
    pub category: Option<String>,
    pub vendor_id: Option<i64>,
    pub company_id: Option<i64>,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match expense_repository::list_expenses(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match expense_repository::get_expense(state.db.as_ref(), id).await {
        Ok(Some(exp)) => Json(serde_json::json!(exp)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<ExpensePayload>) -> Json<serde_json::Value> {
    match expense_repository::create_expense(
        state.db.as_ref(),
        &payload.description,
        payload.amount,
        payload.date.as_deref(),
        payload.category.as_deref(),
        payload.vendor_id,
        payload.company_id,
    ).await {
        Ok(exp) => Json(serde_json::json!(exp)),
        Err(e) => {
            tracing::error!("create expense error: {}", e);
            Json(serde_json::json!(null))
        }
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<ExpensePayload>) -> Json<serde_json::Value> {
    match expense_repository::update_expense(
        state.db.as_ref(),
        id,
        &payload.description,
        payload.amount,
        payload.date.as_deref(),
        payload.category.as_deref(),
        payload.vendor_id,
        payload.company_id,
    ).await {
        Ok(exp) => Json(serde_json::json!(exp)),
        Err(e) => {
            tracing::error!("update expense error: {}", e);
            Json(serde_json::json!(null))
        }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match expense_repository::delete_expense(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
