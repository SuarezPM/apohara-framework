use crate::hooks::state;
use serde_json::json;

pub fn handle() -> Option<String> {
    let _ = state::update(|v| {
        let n = v["toolCalls"].as_i64().unwrap_or(0);
        v["toolCalls"] = json!(n + 1);
    });
    None
}
