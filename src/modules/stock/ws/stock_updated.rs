use serde_json::Value;

/// Handle a "stock-updated" event. Returns the payload to broadcast.
pub fn handle(payload: Value) -> Value {
    serde_json::json!({
        "product_id": payload.get("product_id").cloned().unwrap_or(Value::Null),
        "qty": payload.get("qty").cloned().unwrap_or(Value::Null),
        "updated_at": chrono::Utc::now().to_rfc3339()
    })
}
