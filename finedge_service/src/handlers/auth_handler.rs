use axum::{extract::State, http::{HeaderMap, StatusCode}, Json, response::IntoResponse};
use cookie::Cookie;
use serde::Deserialize;
use std::sync::Arc;

use crate::models::user::User;
use crate::utils::jwt;
use crate::repositories::user_repository;
use sqlx::PgPool;

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::SaltString;
use rand::rngs::OsRng;

#[derive(Clone)]
pub struct AppState {
    pub auth_secret: String,
    pub db: Option<PgPool>,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub email: String,
    pub name: String,
    pub password: String,
}

pub async fn login(State(state): State<Arc<AppState>>, Json(payload): Json<LoginPayload>) -> impl IntoResponse {
    // Try to find user in DB or fallback to demo user
    let user_opt = user_repository::find_by_email(state.db.as_ref(), &payload.email).await;
    if let Some(user) = user_opt {
        // Verify password if we have a stored hash.
        let mut password_ok = false;
        if let Some(stored_hash) = &user.password_hash {
            if let Ok(parsed) = PasswordHash::new(stored_hash) {
                password_ok = Argon2::default().verify_password(payload.password.as_bytes(), &parsed).is_ok();
            }
        } else {
            // No stored hash: allow demo fallback when DB is not configured and user is the demo user
            if state.db.is_none() && user.email == "demo@finedge.com" {
                password_ok = true;
            }
        }

        if !password_ok {
            return (StatusCode::UNAUTHORIZED, HeaderMap::new(), Json(serde_json::json!({ "error": "Invalid credentials" }))).into_response();
        }
        match jwt::create_token(&user.id, &user.email, &user.name, &state.auth_secret, 60 * 60 * 24 * 7) {
            Ok(token) => {
                let mut headers = HeaderMap::new();
                let cookie = Cookie::build("finedge_session", token)
                    .path("/")
                    .http_only(true)
                    .same_site(cookie::SameSite::Lax)
                    .max_age(time::Duration::days(7))
                    .finish();
                headers.insert("set-cookie", cookie.to_string().parse().unwrap());
                return (StatusCode::OK, headers, Json(serde_json::json!({ "user": user }))).into_response();
            }
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, HeaderMap::new(), Json(serde_json::json!({ "error": e.to_string() }))).into_response(),
        }
    } else {
        return (StatusCode::UNAUTHORIZED, HeaderMap::new(), Json(serde_json::json!({ "error": "Invalid credentials" }))).into_response();
    }
}

pub async fn register(State(state): State<Arc<AppState>>, Json(payload): Json<RegisterPayload>) -> impl IntoResponse {
    // Only allow registration when we have a DB configured
    if state.db.is_none() {
        return (StatusCode::SERVICE_UNAVAILABLE, HeaderMap::new(), Json(serde_json::json!({ "error": "Registration requires a configured database" }))).into_response();
    }

    // Hash the password with Argon2
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    match argon2.hash_password(payload.password.as_bytes(), &salt) {
        Ok(hash) => {
            let hash_string = hash.to_string();
            if let Some(created) = user_repository::create_user(state.db.as_ref(), &payload.email, &payload.name, &hash_string).await {
                // create token and set cookie like login
                match jwt::create_token(&created.id, &created.email, &created.name, &state.auth_secret, 60 * 60 * 24 * 7) {
                    Ok(token) => {
                        let mut headers = HeaderMap::new();
                        let cookie = Cookie::build("finedge_session", token)
                            .path("/")
                            .http_only(true)
                            .same_site(cookie::SameSite::Lax)
                            .max_age(time::Duration::days(7))
                            .finish();
                        headers.insert("set-cookie", cookie.to_string().parse().unwrap());
                        return (StatusCode::CREATED, headers, Json(serde_json::json!({ "user": created }))).into_response();
                    }
                    Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, HeaderMap::new(), Json(serde_json::json!({ "error": e.to_string() }))).into_response(),
                }
            } else {
                return (StatusCode::INTERNAL_SERVER_ERROR, HeaderMap::new(), Json(serde_json::json!({ "error": "Failed to create user" }))).into_response();
            }
        }
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, HeaderMap::new(), Json(serde_json::json!({ "error": e.to_string() }))).into_response(),
    }
}

pub async fn me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(cookie_header) = headers.get("cookie") {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for part in cookie_str.split(';').map(|s| s.trim()) {
                if let Ok(c) = Cookie::parse(part) {
                    if c.name() == "finedge_session" {
                        let token = c.value();
                        match jwt::verify_token(token, &state.auth_secret) {
                            Ok(claims) => {
                                let user = User { id: claims.sub, email: claims.email, name: claims.name, company: None, role: "user".to_string(), password_hash: None };
                                return (StatusCode::OK, Json(serde_json::json!({ "user": user }))).into_response();
                            }
                            Err(_) => return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({ "error": "Invalid token" }))).into_response(),
                        }
                    }
                }
            }
        }
    }
    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({ "error": "Not authenticated" }))).into_response()
}

pub async fn logout() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    let cookie = Cookie::build("finedge_session", "")
        .path("/")
        .http_only(true)
        .max_age(time::Duration::seconds(0))
        .finish();
    headers.insert("set-cookie", cookie.to_string().parse().unwrap());
    (StatusCode::OK, headers, Json(serde_json::json!({ "ok": true })))
}
