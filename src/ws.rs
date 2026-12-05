//! WebSocket event registry.
use std::collections::HashMap;

/// Handler signature for a WebSocket event.
type Handler = fn(serde_json::Value) -> serde_json::Value;

/// Registry of event name -> handler. Add a line here for new events.
pub fn registry() -> HashMap<&'static str, Handler> {
    let mut map = HashMap::new();
    map.insert(
        "stock-updated",
        crate::modules::stock::ws::stock_updated::handle as Handler,
    );
    map
}
