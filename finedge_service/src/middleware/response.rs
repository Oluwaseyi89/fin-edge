use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

/// Middleware that wraps JSON responses into a standard envelope:
/// { success: bool, code: u16, data: <...> } on 2xx,
/// and { success: false, code: u16, error: <...> } on errors.
pub async fn structured_response(req: Request<Body>, next: Next) -> Response {
    let response = next.run(req).await;

    let status = response.status();

    // Try to read body bytes. If we can't, return original response.
    let (parts, body) = response.into_parts();
    // Read body bytes with a reasonable cap (10 MiB)
    let bytes = match to_bytes(body, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => return Response::from_parts(parts, Body::empty()),
    };

    // Try to parse as JSON
    let parsed: Result<Value, _> = if bytes.is_empty() {
        Ok(Value::Null)
    } else {
        serde_json::from_slice(&bytes)
    };

    let envelope = match parsed {
        Ok(val) => {
            if status.is_success() {
                json!({"success": true, "code": status.as_u16(), "data": val})
            } else {
                // On non-success, include body as error message if it's a string or object
                json!({"success": false, "code": status.as_u16(), "error": val})
            }
        }
        Err(_) => {
            // If not JSON, return original body unchanged for non-JSON responses
            // reconstruct original response
            let body = Body::from(bytes);
            return Response::from_parts(parts, body.into());
        }
    };

    let new_body = Json(envelope).into_response();
    // Preserve original headers except content-length; replace with new body
    let (mut new_parts, new_body) = new_body.into_parts();
    // carry over status code from original (already encoded in envelope)
    new_parts.status = status;
    // ensure content-type is application/json
    new_parts.headers.insert(
        axum::http::header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static("application/json"),
    );

    Response::from_parts(new_parts, new_body)
}

/// Fallback handler for unmatched routes. Returns a structured 404 JSON response.
pub async fn not_found() -> impl IntoResponse {
    let body = json!({
        "success": false,
        "code": StatusCode::NOT_FOUND.as_u16(),
        "error": "The requested resource was not found"
    });
    (StatusCode::NOT_FOUND, Json(body))
}
