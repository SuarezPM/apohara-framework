use crate::mcp::protocol::{Classified, Incoming, InitializeResult, PROTOCOL_VERSION, PROTOCOL_VERSION_FALLBACK};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::{oneshot, Mutex as AsyncMutex};
use tokio::time::{timeout, Duration};

#[derive(Debug)]
pub enum McpError {
    Transport(String),
    Protocol { code: i64, message: String },
    Timeout,
    VersionUnsupported(String),
}

impl std::fmt::Display for McpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            McpError::Transport(m) => write!(f, "transporte MCP: {m}"),
            McpError::Protocol { code, message } => write!(f, "error MCP {code}: {message}"),
            McpError::Timeout => write!(f, "timeout esperando respuesta MCP"),
            McpError::VersionUnsupported(v) => write!(f, "protocolVersion no soportada: {v}"),
        }
    }
}
impl std::error::Error for McpError {}

type Pending = Arc<StdMutex<HashMap<u64, oneshot::Sender<Result<Value, Value>>>>>;

pub struct McpClient {
    writer: AsyncMutex<Box<dyn AsyncWrite + Unpin + Send>>,
    next_id: AtomicU64,
    pending: Pending,
}

impl McpClient {
    /// Arranca el cliente sobre un par read/write. Spawnea el task lector.
    pub fn start<R, W>(reader: R, writer: W) -> Arc<Self>
    where
        R: AsyncRead + Unpin + Send + 'static,
        W: AsyncWrite + Unpin + Send + 'static,
    {
        let pending: Pending = Arc::new(StdMutex::new(HashMap::new()));
        let reader_pending = pending.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(reader).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.trim().is_empty() {
                    continue;
                }
                let Ok(incoming) = serde_json::from_str::<Incoming>(&line) else {
                    continue;
                };
                if let Some(Classified::Response { id, result }) = incoming.classify() {
                    if let Some(tx) = reader_pending.lock().unwrap().remove(&id) {
                        let _ = tx.send(result);
                    }
                }
                // Notificaciones y requests del server (ping/sampling) se ignoran en R3.
            }
            // EOF/error: fallar todos los pending.
            let mut p = reader_pending.lock().unwrap();
            for (_, tx) in p.drain() {
                let _ = tx.send(Err(json!({ "message": "conexión cerrada" })));
            }
        });
        Arc::new(McpClient {
            writer: AsyncMutex::new(Box::new(writer)),
            next_id: AtomicU64::new(1),
            pending,
        })
    }

    async fn write_line(&self, line: &str) -> Result<(), McpError> {
        let mut w = self.writer.lock().await;
        w.write_all(line.as_bytes()).await.map_err(|e| McpError::Transport(e.to_string()))?;
        w.write_all(b"\n").await.map_err(|e| McpError::Transport(e.to_string()))?;
        w.flush().await.map_err(|e| McpError::Transport(e.to_string()))?;
        Ok(())
    }

    async fn request(&self, method: &str, params: Value) -> Result<Value, McpError> {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if let Err(e) = self.write_line(&msg.to_string()).await {
            self.pending.lock().unwrap().remove(&id);
            return Err(e);
        }
        match timeout(Duration::from_secs(30), rx).await {
            Ok(Ok(Ok(result))) => Ok(result),
            Ok(Ok(Err(err))) => Err(McpError::Protocol {
                code: err.get("code").and_then(Value::as_i64).unwrap_or(0),
                message: err.get("message").and_then(Value::as_str).unwrap_or("").to_string(),
            }),
            Ok(Err(_)) => Err(McpError::Transport("canal cerrado".to_string())),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                Err(McpError::Timeout)
            }
        }
    }

    async fn notify(&self, method: &str, params: Option<Value>) -> Result<(), McpError> {
        let mut msg = json!({ "jsonrpc": "2.0", "method": method });
        if let Some(p) = params {
            msg["params"] = p;
        }
        self.write_line(&msg.to_string()).await
    }

    pub async fn initialize(&self, name: &str, version: &str) -> Result<InitializeResult, McpError> {
        let params = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": name, "version": version }
        });
        let result = self.request("initialize", params).await?;
        let init: InitializeResult =
            serde_json::from_value(result).map_err(|e| McpError::Transport(e.to_string()))?;
        if init.protocol_version != PROTOCOL_VERSION && init.protocol_version != PROTOCOL_VERSION_FALLBACK {
            return Err(McpError::VersionUnsupported(init.protocol_version));
        }
        self.notify("notifications/initialized", None).await?;
        Ok(init)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncWriteExt, BufReader};

    #[tokio::test]
    async fn test_initialize_handshake() {
        let (client_io, server_io) = tokio::io::duplex(8192);
        let (cr, cw) = tokio::io::split(client_io);
        let (sr, mut sw) = tokio::io::split(server_io);

        tokio::spawn(async move {
            let mut lines = BufReader::new(sr).lines();
            let line = lines.next_line().await.unwrap().unwrap();
            let req: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(req["method"], "initialize");
            let id = req["id"].as_u64().unwrap();
            let resp = json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"mock","version":"1"}}});
            sw.write_all(format!("{resp}\n").as_bytes()).await.unwrap();
            sw.flush().await.unwrap();
            let n = lines.next_line().await.unwrap().unwrap();
            let nv: Value = serde_json::from_str(&n).unwrap();
            assert_eq!(nv["method"], "notifications/initialized");
        });

        let client = McpClient::start(cr, cw);
        let init = client.initialize("apohara", "1.0.0").await.unwrap();
        assert_eq!(init.protocol_version, "2025-06-18");
    }

    #[tokio::test]
    async fn test_request_fails_on_eof() {
        let (client_io, server_io) = tokio::io::duplex(8192);
        let (cr, cw) = tokio::io::split(client_io);
        drop(server_io); // cierra el otro extremo → el lector del cliente recibe EOF
        let client = McpClient::start(cr, cw);
        assert!(client.initialize("a", "1").await.is_err());
    }
}
