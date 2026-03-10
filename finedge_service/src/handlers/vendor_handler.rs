use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::vendor_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct VendorPayload {
    pub name: String,
    pub contact: Option<String>,
    pub company_id: Option<i64>,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match vendor_repository::list_vendors(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match vendor_repository::get_vendor(state.db.as_ref(), id).await {
        Ok(Some(v)) => Json(serde_json::json!(v)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<VendorPayload>) -> Json<serde_json::Value> {
    match vendor_repository::create_vendor(state.db.as_ref(), &payload.name, payload.contact.as_deref(), payload.company_id).await {
        Ok(v) => Json(serde_json::json!(v)),
        Err(e) => { tracing::error!("create vendor error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<VendorPayload>) -> Json<serde_json::Value> {
    match vendor_repository::update_vendor(state.db.as_ref(), id, &payload.name, payload.contact.as_deref(), payload.company_id).await {
        Ok(v) => Json(serde_json::json!(v)),
        Err(e) => { tracing::error!("update vendor error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match vendor_repository::delete_vendor(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
