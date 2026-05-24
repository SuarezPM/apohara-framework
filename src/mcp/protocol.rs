use serde::Deserialize;
use serde_json::Value;

pub const PROTOCOL_VERSION: &str = "2025-06-18";
pub const PROTOCOL_VERSION_FALLBACK: &str = "2024-11-05";

/// Mensaje entrante crudo (antes de clasificar).
#[derive(Debug, Deserialize)]
pub struct Incoming {
    #[serde(default)]
    pub id: Option<Value>,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub result: Option<Value>,
    #[serde(default)]
    pub error: Option<Value>,
}

#[derive(Debug, PartialEq)]
pub enum Classified {
    Response { id: u64, result: Result<Value, Value> },
    Notification { method: String },
    ServerRequest { id: Value, method: String },
}

impl Incoming {
    pub fn classify(self) -> Option<Classified> {
        match (self.id, self.method) {
            (Some(id), None) => {
                let idn = id.as_u64()?;
                let result = match self.error {
                    Some(e) => Err(e),
                    None => Ok(self.result.unwrap_or(Value::Null)),
                };
                Some(Classified::Response { id: idn, result })
            }
            (None, Some(method)) => Some(Classified::Notification { method }),
            (Some(id), Some(method)) => Some(Classified::ServerRequest { id, method }),
            (None, None) => None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    #[serde(default)]
    pub protocol_version: String,
    #[serde(default)]
    pub capabilities: Value,
    #[serde(default)]
    pub server_info: Value,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub input_schema: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsListResult {
    #[serde(default)]
    pub tools: Vec<Tool>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallToolResult {
    #[serde(default)]
    pub content: Value,
    #[serde(default)]
    pub is_error: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_classify_response() {
        let inc: Incoming = serde_json::from_str(r#"{"jsonrpc":"2.0","id":2,"result":{"ok":true}}"#).unwrap();
        match inc.classify() {
            Some(Classified::Response { id, result }) => {
                assert_eq!(id, 2);
                assert_eq!(result.unwrap()["ok"], true);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_classify_error_response() {
        let inc: Incoming = serde_json::from_str(r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32601,"message":"nope"}}"#).unwrap();
        match inc.classify() {
            Some(Classified::Response { id, result }) => {
                assert_eq!(id, 3);
                assert!(result.is_err());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_classify_notification() {
        let inc: Incoming = serde_json::from_str(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert_eq!(
            inc.classify(),
            Some(Classified::Notification { method: "notifications/initialized".to_string() })
        );
    }

    #[test]
    fn test_classify_server_request() {
        let inc: Incoming = serde_json::from_str(r#"{"jsonrpc":"2.0","id":"abc","method":"ping"}"#).unwrap();
        match inc.classify() {
            Some(Classified::ServerRequest { method, .. }) => assert_eq!(method, "ping"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_parse_initialize_result() {
        let r: InitializeResult = serde_json::from_value(json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "x", "version": "1"}
        })).unwrap();
        assert_eq!(r.protocol_version, "2025-06-18");
    }

    #[test]
    fn test_parse_tools_list() {
        let r: ToolsListResult = serde_json::from_value(json!({
            "tools": [{"name":"get_weather","description":"d","inputSchema":{"type":"object"}}],
            "nextCursor": "c2"
        })).unwrap();
        assert_eq!(r.tools.len(), 1);
        assert_eq!(r.tools[0].name, "get_weather");
        assert_eq!(r.next_cursor.as_deref(), Some("c2"));
    }

    #[test]
    fn test_parse_call_result() {
        let r: CallToolResult = serde_json::from_value(json!({
            "content": [{"type":"text","text":"hola"}],
            "isError": false
        })).unwrap();
        assert!(!r.is_error);
        assert_eq!(r.content[0]["text"], "hola");
    }
}
