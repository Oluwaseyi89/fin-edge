use axum::response::Json;
use serde_json::json;

pub async fn spending() -> Json<serde_json::Value> {
    let data = vec![
        json!({ "name": "Jan", "amount": 4500 }),
        json!({ "name": "Feb", "amount": 5200 }),
        json!({ "name": "Mar", "amount": 4800 }),
        json!({ "name": "Apr", "amount": 6100 }),
        json!({ "name": "May", "amount": 5500 }),
        json!({ "name": "Jun", "amount": 5900 }),
    ];
    Json(json!(data))
}

pub async fn categories() -> Json<serde_json::Value> {
    let data = vec![
        json!({ "name": "Operations", "value": 35, "color": "#3b82f6" }),
        json!({ "name": "Marketing", "value": 25, "color": "#ef4444" }),
        json!({ "name": "Payroll", "value": 30, "color": "#10b981" }),
        json!({ "name": "Other", "value": 10, "color": "#f59e0b" }),
    ];
    Json(json!(data))
}

pub async fn transactions() -> Json<serde_json::Value> {
    let data = vec![
        json!({ "id": 1, "description": "Office Supplies", "amount": -450.00, "date": "2024-01-15", "category": "Operations" }),
        json!({ "id": 2, "description": "Client Payment", "amount": 2500.00, "date": "2024-01-14", "category": "Revenue" }),
        json!({ "id": 3, "description": "Software Subscription", "amount": -99.99, "date": "2024-01-13", "category": "Tech" }),
        json!({ "id": 4, "description": "Marketing Campaign", "amount": -1200.00, "date": "2024-01-12", "category": "Marketing" }),
        json!({ "id": 5, "description": "Consulting Fee", "amount": -800.00, "date": "2024-01-11", "category": "Services" }),
    ];
    Json(json!(data))
}
