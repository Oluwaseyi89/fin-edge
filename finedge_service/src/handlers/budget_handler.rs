use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::budget_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct BudgetPayload {
    pub name: String,
    pub amount: f64,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub company_id: Option<i64>,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match budget_repository::list_budgets(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match budget_repository::get_budget(state.db.as_ref(), id).await {
        Ok(Some(b)) => Json(serde_json::json!(b)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<BudgetPayload>) -> Json<serde_json::Value> {
    match budget_repository::create_budget(
        state.db.as_ref(),
        &payload.name,
        payload.amount,
        payload.start_date.as_deref(),
        payload.end_date.as_deref(),
        payload.company_id,
    ).await {
        Ok(b) => Json(serde_json::json!(b)),
        Err(e) => { tracing::error!("create budget error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<BudgetPayload>) -> Json<serde_json::Value> {
    match budget_repository::update_budget(
        state.db.as_ref(),
        id,
        &payload.name,
        payload.amount,
        payload.start_date.as_deref(),
        payload.end_date.as_deref(),
        payload.company_id,
    ).await {
        Ok(b) => Json(serde_json::json!(b)),
        Err(e) => { tracing::error!("update budget error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match budget_repository::delete_budget(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
