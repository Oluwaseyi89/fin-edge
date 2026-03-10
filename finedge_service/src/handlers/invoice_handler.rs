use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::invoice_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct InvoicePayload {
    pub vendor_id: Option<i64>,
    pub amount: f64,
    pub due_date: Option<String>,
    pub status: Option<String>,
    pub company_id: Option<i64>,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match invoice_repository::list_invoices(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match invoice_repository::get_invoice(state.db.as_ref(), id).await {
        Ok(Some(inv)) => Json(serde_json::json!(inv)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<InvoicePayload>) -> Json<serde_json::Value> {
    match invoice_repository::create_invoice(state.db.as_ref(), payload.vendor_id, payload.amount, payload.due_date.as_deref(), payload.status.as_deref(), payload.company_id).await {
        Ok(inv) => Json(serde_json::json!(inv)),
        Err(e) => { tracing::error!("create invoice error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn update(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<InvoicePayload>) -> Json<serde_json::Value> {
    match invoice_repository::update_invoice(state.db.as_ref(), id, payload.vendor_id, payload.amount, payload.due_date.as_deref(), payload.status.as_deref(), payload.company_id).await {
        Ok(inv) => Json(serde_json::json!(inv)),
        Err(e) => { tracing::error!("update invoice error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match invoice_repository::delete_invoice(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
