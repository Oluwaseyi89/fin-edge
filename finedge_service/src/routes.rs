use axum::routing::{get, post};
use axum::Router;
use std::sync::Arc;

use crate::handlers::auth_handler::{login, logout, me, register, AppState};
use crate::middleware::{logger, not_found, structured_response};
use crate::handlers::dashboard_handler::{spending, categories, transactions};
use crate::handlers::expense_handler::{list as list_expenses, create as create_expense, get as get_expense, update as update_expense, delete as delete_expense};
use crate::handlers::budget_handler::{list as list_budgets, create as create_budget, get as get_budget, update as update_budget, delete as delete_budget};
use crate::handlers::vendor_handler::{list as list_vendors, create as create_vendor, get as get_vendor, update as update_vendor, delete as delete_vendor};
use crate::handlers::invoice_handler::{list as list_invoices, create as create_invoice, get as get_invoice, update as update_invoice, delete as delete_invoice};
use crate::handlers::company_handler::{list as list_companies, create as create_company, get as get_company, update as update_company, delete as delete_company};
use crate::handlers::notification_handler::{list as list_notifications, create as create_notification, get as get_notification, mark_read as mark_notification_read, delete as delete_notification};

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
        .route("/api/expenses", get(list_expenses).post(create_expense))
        .route("/api/expenses/:id", get(get_expense).put(update_expense).delete(delete_expense))
        .route("/api/budgets", get(list_budgets).post(create_budget))
        .route("/api/budgets/:id", get(get_budget).put(update_budget).delete(delete_budget))
        .route("/api/vendors", get(list_vendors).post(create_vendor))
        .route("/api/vendors/:id", get(get_vendor).put(update_vendor).delete(delete_vendor))
        .route("/api/invoices", get(list_invoices).post(create_invoice))
        .route("/api/invoices/:id", get(get_invoice).put(update_invoice).delete(delete_invoice))
        .route("/api/companies", get(list_companies).post(create_company))
        .route("/api/companies/:id", get(get_company).put(update_company).delete(delete_company))
        .route("/api/notifications", get(list_notifications).post(create_notification))
        .route("/api/notifications/:id", get(get_notification).put(mark_notification_read).delete(delete_notification))
        .with_state(state)
        .fallback(not_found)
        .layer(axum::middleware::from_fn(structured_response))
        .layer(axum::middleware::from_fn(logger))
}
