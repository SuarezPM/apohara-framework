use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

pub fn socket_path() -> PathBuf {
    let base = std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    base.join(".apohara").join("daemon.sock")
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum IpcRequest {
    Call {
        server: String,
        tool: String,
        #[serde(default)]
        arguments: Value,
    },
    Status,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IpcResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub content: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub is_error: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub servers: Option<Value>,
}

impl IpcResponse {
    pub fn err(msg: impl Into<String>) -> Self {
        IpcResponse { ok: false, error: Some(msg.into()), content: None, is_error: None, servers: None }
    }
    pub fn call_ok(content: Value, is_error: bool) -> Self {
        IpcResponse { ok: true, error: None, content: Some(content), is_error: Some(is_error), servers: None }
    }
    pub fn status_ok(servers: Value) -> Self {
        IpcResponse { ok: true, error: None, content: None, is_error: None, servers: Some(servers) }
    }
}

/// Lado cliente: conecta al socket del daemon, manda una request, devuelve la response.
pub async fn send_request(req: &IpcRequest) -> Result<IpcResponse, String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::UnixStream;
    let path = socket_path();
    let stream = UnixStream::connect(&path).await.map_err(|_| {
        format!("daemon no está corriendo (corré `apohara daemon`); socket: {}", path.display())
    })?;
    let (read, mut write) = stream.into_split();
    let line = serde_json::to_string(req).map_err(|e| e.to_string())?;
    write.write_all(line.as_bytes()).await.map_err(|e| e.to_string())?;
    write.write_all(b"\n").await.map_err(|e| e.to_string())?;
    write.flush().await.map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(read);
    let mut resp_line = String::new();
    reader.read_line(&mut resp_line).await.map_err(|e| e.to_string())?;
    serde_json::from_str(&resp_line).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_request_call_roundtrip() {
        let req = IpcRequest::Call { server: "memory".into(), tool: "t".into(), arguments: json!({"a":1}) };
        let s = serde_json::to_string(&req).unwrap();
        assert!(s.contains("\"op\":\"call\""), "got: {s}");
        let back: IpcRequest = serde_json::from_str(&s).unwrap();
        assert!(matches!(back, IpcRequest::Call { .. }));
    }

    #[test]
    fn test_request_status_roundtrip() {
        let s = serde_json::to_string(&IpcRequest::Status).unwrap();
        assert!(s.contains("\"op\":\"status\""), "got: {s}");
        let back: IpcRequest = serde_json::from_str(&s).unwrap();
        assert!(matches!(back, IpcRequest::Status));
    }

    #[test]
    fn test_response_constructors() {
        let e = IpcResponse::err("boom");
        assert!(!e.ok && e.error.as_deref() == Some("boom"));
        let c = IpcResponse::call_ok(json!([{"text":"x"}]), false);
        assert!(c.ok && c.is_error == Some(false));
        let st = IpcResponse::status_ok(json!([]));
        assert!(st.ok && st.servers.is_some());
        let back: IpcResponse = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(back.ok);
    }
}
