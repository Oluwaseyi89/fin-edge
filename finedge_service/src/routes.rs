use axum::routing::{get, post};
use axum::Router;
use std::sync::Arc;

use crate::handlers::auth_handler::{login, logout, me, register, AppState};
use crate::handlers::dashboard_handler::{spending, categories, transactions};

pub fn create_router(auth_secret: String, db: Option<sqlx::PgPool>) -> Router {
    let state = Arc::new(AppState { auth_secret, db });

    Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/register", post(register))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(me))
        .route("/api/dashboard/spending", get(spending))
        .route("/api/dashboard/categories", get(categories))
        .route("/api/dashboard/transactions", get(transactions))
        .with_state(state)
}
