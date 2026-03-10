use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::company_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct CompanyPayload {
    pub name: String,
    pub address: Option<String>,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match company_repository::list_companies(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match company_repository::get_company(state.db.as_ref(), id).await {
        Ok(Some(c)) => Json(serde_json::json!(c)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<CompanyPayload>) -> Json<serde_json::Value> {
    match company_repository::create_company(state.db.as_ref(), &payload.name, payload.address.as_deref()).await {
        Ok(c) => Json(serde_json::json!(c)),
        Err(e) => { tracing::error!("create company error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<CompanyPayload>) -> Json<serde_json::Value> {
    match company_repository::update_company(state.db.as_ref(), id, &payload.name, payload.address.as_deref()).await {
        Ok(c) => Json(serde_json::json!(c)),
        Err(e) => { tracing::error!("update company error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match company_repository::delete_company(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
