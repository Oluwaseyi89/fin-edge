use axum::{extract::{State, Path}, response::Json};
use std::sync::Arc;

use crate::repositories::notification_repository;
use crate::handlers::auth_handler::AppState;

#[derive(serde::Deserialize)]
pub struct NotificationPayload {
    pub user_id: Option<i64>,
    pub message: String,
}

pub async fn list(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match notification_repository::list_notifications(state.db.as_ref()).await {
        Ok(list) => Json(serde_json::json!(list)),
        Err(_) => Json(serde_json::json!([])),
    }
}

pub async fn get(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match notification_repository::get_notification(state.db.as_ref(), id).await {
        Ok(Some(n)) => Json(serde_json::json!(n)),
        _ => Json(serde_json::json!(null)),
    }
}

pub async fn create(State(state): State<Arc<AppState>>, axum::Json(payload): axum::Json<NotificationPayload>) -> Json<serde_json::Value> {
    match notification_repository::create_notification(state.db.as_ref(), payload.user_id, &payload.message).await {
        Ok(n) => Json(serde_json::json!(n)),
        Err(e) => { tracing::error!("create notification error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn mark_read(State(state): State<Arc<AppState>>, Path(id): Path<i64>, axum::Json(payload): axum::Json<serde_json::Value>) -> Json<serde_json::Value> {
    let read = payload.get("read").and_then(|v| v.as_bool()).unwrap_or(true);
    match notification_repository::mark_read(state.db.as_ref(), id, read).await {
        Ok(n) => Json(serde_json::json!(n)),
        Err(e) => { tracing::error!("mark read error: {}", e); Json(serde_json::json!(null)) }
    }
}

pub async fn delete(State(state): State<Arc<AppState>>, Path(id): Path<i64>) -> Json<serde_json::Value> {
    match notification_repository::delete_notification(state.db.as_ref(), id).await {
        Ok(true) => Json(serde_json::json!({"deleted": true})),
        _ => Json(serde_json::json!({"deleted": false})),
    }
}
