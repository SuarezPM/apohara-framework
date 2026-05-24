# R3 — Daemon MCP: cliente + IPC · Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cliente MCP real (JSON-RPC sobre stdio) + daemon que spawnea los MCP servers habilitados, hace el handshake, lista tools, y expone invocación vía unix socket (`apohara call`/`status`).

**Architecture:** `mcp::client::McpClient` (genérico sobre `AsyncRead+AsyncWrite`, NDJSON, matching por id) habla MCP; `daemon::run` spawnea servers (wirea child stdout/stdin), guarda un registry de conexiones, y atiende un `UnixListener` enrutando `tools/call`. Spec: `docs/superpowers/specs/2026-05-24-r3-mcp-daemon-design.md`.

**Tech Stack:** Rust 2021, tokio "full" (process, net-unix, signal, sync, io, time — ya presente), serde_json. Sin deps nuevas.

---

## Mapa de archivos

| Archivo | Responsabilidad | Acción |
|---------|-----------------|--------|
| `src/mcp/protocol.rs` | tipos JSON-RPC/MCP (Incoming/Classified + result types) | Crear (T1) |
| `src/mcp/client.rs` | `McpClient` (handshake, list, call) sobre streams | Crear (T2, T3) |
| `src/mcp/mod.rs` | declara protocol+client | Reescribir (T1) |
| `src/mcp/{browser,filesystem,memory,shell,jira,bright_data}.rs` | stubs falsos | **Eliminar** (T1) |
| `src/daemon/mod.rs` | spawn servers + orquestación + socket | Crear (T4), ampliar (T5) |
| `src/daemon/ipc.rs` | protocolo IPC (tipos + cliente del socket) | Crear (T5) |
| `src/lib.rs` | exports | Ajustar (T1, T4) |
| `src/main.rs` | `daemon`/`call`/`status` | Modificar (T4, T5) |

**Hito intermedio:** tras T4, el cliente MCP + daemon (spawn/list/vivo con Ctrl-C) funcionan; IPC/`call` es T5.

---

## Task 1: Tipos del protocolo MCP + limpieza de stubs

**Files:**
- Create: `src/mcp/protocol.rs`
- Modify: `src/mcp/mod.rs` (reescritura)
- Modify: `src/lib.rs`
- Delete: `src/mcp/{browser,filesystem,memory,shell,jira,bright_data}.rs`

- [ ] **Step 1: Crear `src/mcp/protocol.rs` (tipos + tests)**

```rust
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
```

- [ ] **Step 2: Reescribir `src/mcp/mod.rs`**

Reemplazar TODO el contenido por:

```rust
pub mod protocol;
```

- [ ] **Step 3: Eliminar los 6 stubs y limpiar `src/lib.rs`**

```bash
git rm src/mcp/browser.rs src/mcp/filesystem.rs src/mcp/memory.rs src/mcp/shell.rs src/mcp/jira.rs src/mcp/bright_data.rs
```

En `src/lib.rs`, eliminar la línea:
```rust
pub use mcp::{browser, filesystem, memory, shell, jira, bright_data};
```
(Dejar `pub mod mcp;`.)

- [ ] **Step 4: Correr tests + build**

Run: `cargo test --lib mcp::protocol && cargo build 2>&1 | grep "warning:"`
Expected: 7 tests de protocol en verde; build solo con el warning preexistente de `memory.rs`... **OJO**: `mcp/memory.rs` se eliminó, así que ese warning desaparece. Expected ahora: **sin warnings** (o solo `filesystem.rs` manual_flatten si quedara — también se eliminó). Resultado: `cargo build` sin warnings.

- [ ] **Step 5: Commit**

```bash
git add src/mcp/protocol.rs src/mcp/mod.rs src/lib.rs
git commit -m "feat(mcp): tipos del protocolo MCP; elimina stubs falsos" \
  -m "protocol.rs: Incoming/Classified (clasificacion response/notification/server-req) + InitializeResult/Tool/ToolsListResult/CallToolResult (camelCase, tolerantes). Elimina los 6 stubs MCP falsos y sus re-exports." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 2: `McpClient` — núcleo + handshake

**Files:**
- Create: `src/mcp/client.rs`
- Modify: `src/mcp/mod.rs`

- [ ] **Step 1: Crear `src/mcp/client.rs` (núcleo + initialize + tests)**

```rust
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
```

- [ ] **Step 2: Declarar el módulo en `src/mcp/mod.rs`**

```rust
pub mod client;
pub mod protocol;
```

- [ ] **Step 3: Correr los tests**

Run: `cargo test --lib mcp::client`
Expected: PASS — 2 tests (`test_initialize_handshake`, `test_request_fails_on_eof`).

- [ ] **Step 4: Commit**

```bash
git add src/mcp/client.rs src/mcp/mod.rs
git commit -m "feat(mcp): McpClient nucleo + handshake initialize" \
  -m "Cliente generico sobre AsyncRead+AsyncWrite: task lector NDJSON que rutea respuestas por id, request/notify con timeout, initialize (valida protocolVersion + notifications/initialized). Testeable con tokio::io::duplex." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 3: `McpClient` — `tools/list` y `tools/call`

**Files:**
- Modify: `src/mcp/client.rs`

- [ ] **Step 1: Añadir `list_tools` y `call_tool` al `impl McpClient`**

Insertar dentro de `impl McpClient` (después de `initialize`):

```rust
    pub async fn list_tools(&self) -> Result<Vec<crate::mcp::protocol::Tool>, McpError> {
        use crate::mcp::protocol::ToolsListResult;
        let mut all = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = match &cursor {
                Some(c) => json!({ "cursor": c }),
                None => json!({}),
            };
            let result = self.request("tools/list", params).await?;
            let page: ToolsListResult =
                serde_json::from_value(result).map_err(|e| McpError::Transport(e.to_string()))?;
            all.extend(page.tools);
            match page.next_cursor {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }
        Ok(all)
    }

    pub async fn call_tool(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<crate::mcp::protocol::CallToolResult, McpError> {
        let params = json!({ "name": name, "arguments": arguments });
        let result = self.request("tools/call", params).await?;
        serde_json::from_value(result).map_err(|e| McpError::Transport(e.to_string()))
    }
```

- [ ] **Step 2: Añadir tests dentro de `mod tests` (antes del `}` de cierre)**

```rust
    #[tokio::test]
    async fn test_list_tools_paginated() {
        let (client_io, server_io) = tokio::io::duplex(8192);
        let (cr, cw) = tokio::io::split(client_io);
        let (sr, mut sw) = tokio::io::split(server_io);
        tokio::spawn(async move {
            let mut lines = BufReader::new(sr).lines();
            let l1 = lines.next_line().await.unwrap().unwrap();
            let r1: Value = serde_json::from_str(&l1).unwrap();
            assert_eq!(r1["method"], "tools/list");
            let id1 = r1["id"].as_u64().unwrap();
            let resp1 = json!({"jsonrpc":"2.0","id":id1,"result":{"tools":[{"name":"a"}],"nextCursor":"p2"}});
            sw.write_all(format!("{resp1}\n").as_bytes()).await.unwrap();
            let l2 = lines.next_line().await.unwrap().unwrap();
            let r2: Value = serde_json::from_str(&l2).unwrap();
            assert_eq!(r2["params"]["cursor"], "p2");
            let id2 = r2["id"].as_u64().unwrap();
            let resp2 = json!({"jsonrpc":"2.0","id":id2,"result":{"tools":[{"name":"b"}]}});
            sw.write_all(format!("{resp2}\n").as_bytes()).await.unwrap();
            sw.flush().await.unwrap();
        });
        let client = McpClient::start(cr, cw);
        let tools = client.list_tools().await.unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[0].name, "a");
        assert_eq!(tools[1].name, "b");
    }

    #[tokio::test]
    async fn test_call_tool() {
        let (client_io, server_io) = tokio::io::duplex(8192);
        let (cr, cw) = tokio::io::split(client_io);
        let (sr, mut sw) = tokio::io::split(server_io);
        tokio::spawn(async move {
            let mut lines = BufReader::new(sr).lines();
            let l = lines.next_line().await.unwrap().unwrap();
            let r: Value = serde_json::from_str(&l).unwrap();
            assert_eq!(r["method"], "tools/call");
            assert_eq!(r["params"]["name"], "echo");
            let id = r["id"].as_u64().unwrap();
            let resp = json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":"hi"}],"isError":false}});
            sw.write_all(format!("{resp}\n").as_bytes()).await.unwrap();
            sw.flush().await.unwrap();
        });
        let client = McpClient::start(cr, cw);
        let res = client.call_tool("echo", json!({"x":1})).await.unwrap();
        assert!(!res.is_error);
        assert_eq!(res.content[0]["text"], "hi");
    }

    #[tokio::test]
    async fn test_out_of_order_responses() {
        let (client_io, server_io) = tokio::io::duplex(8192);
        let (cr, cw) = tokio::io::split(client_io);
        let (sr, mut sw) = tokio::io::split(server_io);
        tokio::spawn(async move {
            let mut lines = BufReader::new(sr).lines();
            let a = lines.next_line().await.unwrap().unwrap();
            let ra: Value = serde_json::from_str(&a).unwrap();
            let b = lines.next_line().await.unwrap().unwrap();
            let rb: Value = serde_json::from_str(&b).unwrap();
            // responder al SEGUNDO primero; eco del nombre de tool en content
            for r in [&rb, &ra] {
                let id = r["id"].as_u64().unwrap();
                let name = r["params"]["name"].as_str().unwrap().to_string();
                let resp = json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":name}],"isError":false}});
                sw.write_all(format!("{resp}\n").as_bytes()).await.unwrap();
            }
            sw.flush().await.unwrap();
        });
        let client = McpClient::start(cr, cw);
        let (ra, rb) = tokio::join!(
            client.call_tool("toolA", json!({})),
            client.call_tool("toolB", json!({}))
        );
        assert_eq!(ra.unwrap().content[0]["text"], "toolA");
        assert_eq!(rb.unwrap().content[0]["text"], "toolB");
    }
```

- [ ] **Step 3: Correr los tests**

Run: `cargo test --lib mcp::client`
Expected: PASS — 5 tests (2 de T2 + 3 nuevos).

- [ ] **Step 4: Commit**

```bash
git add src/mcp/client.rs
git commit -m "feat(mcp): tools/list (paginado) y tools/call" \
  -m "list_tools concatena paginas via cursor/nextCursor. call_tool devuelve CallToolResult (content+isError). Test de respuestas desordenadas confirma matching por id." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 4: Daemon (hito intermedio: spawn + handshake + inventario + Ctrl-C)

**Files:**
- Create: `src/daemon/mod.rs`
- Modify: `src/lib.rs` (añadir `pub mod daemon;`)
- Modify: `src/main.rs` (wire `Daemon`)

- [ ] **Step 1: Crear `src/daemon/mod.rs`**

```rust
use crate::config::{Config, McpServer};
use crate::mcp::client::McpClient;
use crate::mcp::protocol::Tool;
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

pub struct ServerHandle {
    pub conn: Arc<McpClient>,
    pub tools: Vec<Tool>,
}

async fn spawn_server(s: &McpServer) -> Result<(ServerHandle, Child), String> {
    let args = s.args.clone().unwrap_or_default();
    let mut cmd = Command::new(&s.command);
    cmd.args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true); // red de seguridad ante salida normal/panic (no cubre SIGTERM sin handler)
    if let Some(env) = &s.env {
        cmd.envs(env);
    }
    let mut child = cmd.spawn().map_err(|e| format!("spawn falló: {e}"))?;
    let stdin = child.stdin.take().ok_or("sin stdin")?;
    let stdout = child.stdout.take().ok_or("sin stdout")?;
    let stderr = child.stderr.take().ok_or("sin stderr")?;

    // Drenar stderr → logging (nunca al parser).
    let name = s.name.clone();
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            eprintln!("[mcp:{name}] {line}");
        }
    });

    let conn = McpClient::start(stdout, stdin);
    conn.initialize("apohara", env!("CARGO_PKG_VERSION"))
        .await
        .map_err(|e| format!("initialize falló: {e}"))?;
    let tools = conn.list_tools().await.map_err(|e| format!("tools/list falló: {e}"))?;
    Ok((ServerHandle { conn, tools }, child))
}

pub async fn run(cfg: &Config) -> std::io::Result<()> {
    let mut handles: HashMap<String, ServerHandle> = HashMap::new();
    let mut children: Vec<(String, Child)> = Vec::new();

    for s in cfg.mcp.iter().filter(|s| s.is_enabled()) {
        match spawn_server(s).await {
            Ok((handle, child)) => {
                println!("[APOHARA] {} conectado ({} tools)", s.name, handle.tools.len());
                handles.insert(s.name.clone(), handle);
                children.push((s.name.clone(), child));
            }
            Err(e) => eprintln!("[APOHARA] {} excluido: {e}", s.name),
        }
    }
    println!("[APOHARA] daemon listo: {} servers. Ctrl-C para salir.", handles.len());

    tokio::signal::ctrl_c().await?;
    println!("\n[APOHARA] cerrando...");
    for (name, mut child) in children {
        let _ = child.kill().await;
        let _ = name;
    }
    Ok(())
}
```

- [ ] **Step 2: Declarar el módulo en `src/lib.rs`**

Añadir junto a los otros `pub mod`:

```rust
pub mod daemon;
```

- [ ] **Step 3: Wire `Daemon` en `src/main.rs`**

Cambiar la rama `Commands::Daemon` (que hoy imprime el stub) para que el segundo `match` devuelva `ExitCode`. Reemplazar el bloque del segundo match + el `ExitCode::SUCCESS` final por:

```rust
    match cli.command {
        Commands::Check => {
            print_summary(&path, &cfg);
            ExitCode::SUCCESS
        }
        Commands::Daemon => run_daemon(&cfg),
        Commands::Run { .. } => {
            println!("[APOHARA] config OK. run: no implementado aún (R4+)");
            ExitCode::SUCCESS
        }
        Commands::Shell { .. } => {
            println!("[APOHARA] config OK. shell: no implementado aún (R4+)");
            ExitCode::SUCCESS
        }
        Commands::Plan { .. } => {
            println!("[APOHARA] config OK. plan: no implementado aún (R4+)");
            ExitCode::SUCCESS
        }
        Commands::Version | Commands::Hook { .. } => unreachable!(),
    }
}

fn run_daemon(cfg: &Config) -> ExitCode {
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("[APOHARA] error creando runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match rt.block_on(apohara_lib::daemon::run(cfg)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[APOHARA] daemon: {e}");
            ExitCode::FAILURE
        }
    }
}
```

- [ ] **Step 4: Build + verificación manual (con un MCP server real)**

Run: `cargo build 2>&1 | grep "warning:" || echo "sin warnings"`
Expected: sin warnings.

Verificación manual (requiere `npx`; usa un config mínimo con el server `memory`):
```bash
printf '[[mcp]]\nname="memory"\ncommand="npx"\nargs=["-y","@modelcontextprotocol/server-memory"]\nenabled=true\n' > /tmp/apohara-mcp.toml
timeout 25 ./target/debug/apohara daemon --config /tmp/apohara-mcp.toml &
sleep 20   # primer npx puede tardar (descarga)
# Esperado en stdout: "[APOHARA] memory conectado (N tools)" y "[APOHARA] daemon listo: 1 servers."
kill -INT %1 2>/dev/null; rm -f /tmp/apohara-mcp.toml   # SIGINT = el shutdown limpio que maneja el daemon
```
Expected: el daemon imprime que `memory` conectó con N tools y queda listo. (Si `npx` no está o el server falla, esperado: `[APOHARA] memory excluido: ...` y `daemon listo: 0 servers` — el daemon no crashea.)

- [ ] **Step 5: Commit**

```bash
git add src/daemon/mod.rs src/lib.rs src/main.rs
git commit -m "feat(daemon): spawn de MCP servers + handshake + inventario" \
  -m "daemon::run spawnea los MCP habilitados (tokio::process, stderr drenado aparte), hace initialize + tools/list por cada uno, imprime inventario y vive hasta Ctrl-C (mata los childs). Server que falla -> excluido, el daemon sigue. apohara daemon usa runtime ad-hoc." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 5: IPC — `apohara call` / `status` vía unix socket

**Files:**
- Create: `src/daemon/ipc.rs`
- Modify: `src/daemon/mod.rs` (socket listener en `run` + `handle_conn`)
- Modify: `src/main.rs` (subcomandos `Call`/`Status`)

- [ ] **Step 1: Crear `src/daemon/ipc.rs` (tipos + cliente + tests)**

```rust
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
        matches!(back, IpcRequest::Call { .. });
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
        // round-trip
        let back: IpcResponse = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(back.ok);
    }
}
```

- [ ] **Step 2: Añadir el socket listener a `src/daemon/mod.rs`**

Añadir `pub mod ipc;` al inicio del archivo. Añadir la función `handle_conn` (antes de `run`):

```rust
async fn handle_conn(stream: tokio::net::UnixStream, registry: Arc<HashMap<String, ServerHandle>>) {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let (read, mut write) = stream.into_split();
    let mut reader = BufReader::new(read);
    let mut line = String::new();
    if reader.read_line(&mut line).await.is_err() {
        return;
    }
    let resp = match serde_json::from_str::<ipc::IpcRequest>(&line) {
        Ok(ipc::IpcRequest::Status) => {
            let servers: Vec<_> = registry
                .iter()
                .map(|(name, h)| {
                    serde_json::json!({
                        "name": name,
                        "tools": h.tools.iter().map(|t| &t.name).collect::<Vec<_>>()
                    })
                })
                .collect();
            ipc::IpcResponse::status_ok(serde_json::json!(servers))
        }
        Ok(ipc::IpcRequest::Call { server, tool, arguments }) => match registry.get(&server) {
            None => ipc::IpcResponse::err(format!("server desconocido: {server}")),
            Some(h) => match h.conn.call_tool(&tool, arguments).await {
                Ok(r) => ipc::IpcResponse::call_ok(r.content, r.is_error),
                Err(e) => ipc::IpcResponse::err(e.to_string()),
            },
        },
        Err(e) => ipc::IpcResponse::err(format!("request inválida: {e}")),
    };
    if let Ok(s) = serde_json::to_string(&resp) {
        let _ = write.write_all(s.as_bytes()).await;
        let _ = write.write_all(b"\n").await;
        let _ = write.flush().await;
    }
}
```

Reemplazar el cuerpo de `run` (desde `println!("[APOHARA] daemon listo...` hasta el final) por la versión con socket:

```rust
    let handles = Arc::new(handles);
    let sock = ipc::socket_path();
    if let Some(parent) = sock.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _ = std::fs::remove_file(&sock); // borrar socket stale
    let listener = tokio::net::UnixListener::bind(&sock)?;
    println!(
        "[APOHARA] daemon listo: {} servers; socket {}. Ctrl-C para salir.",
        handles.len(),
        sock.display()
    );

    let reg = handles.clone();
    let accept = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let reg = reg.clone();
            tokio::spawn(handle_conn(stream, reg));
        }
    });

    tokio::signal::ctrl_c().await?;
    println!("\n[APOHARA] cerrando...");
    accept.abort();
    let _ = std::fs::remove_file(&sock);
    for (name, mut child) in children {
        let _ = child.kill().await;
        let _ = name;
    }
    Ok(())
```

(El `let mut handles` y `let mut children` y el loop de `spawn_server` quedan igual que en T4; solo cambia desde el `println! "daemon listo"` en adelante.)

- [ ] **Step 3: Añadir `Call`/`Status` a `src/main.rs`**

Añadir variantes al enum `Commands` (después de `Hook`):

```rust
    /// Invoca una tool de un server vía el daemon
    Call {
        server: String,
        tool: String,
        #[arg(long)]
        args: Option<String>,
    },
    /// Lista los servers y tools que tiene el daemon
    Status,
```

Estas ramas no necesitan config; despacharlas en el primer `match &cli.command` (junto a Version/Hook):

```rust
        Commands::Call { server, tool, args } => {
            return run_ipc_call(server, tool, args.as_deref());
        }
        Commands::Status => {
            return run_ipc_status();
        }
```

Y añadir los helpers (junto a `run_daemon`):

```rust
fn run_ipc_call(server: &str, tool: &str, args: Option<&str>) -> ExitCode {
    let arguments: serde_json::Value = match args {
        Some(s) => match serde_json::from_str(s) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[APOHARA] --args no es JSON válido: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => serde_json::json!({}),
    };
    let req = apohara_lib::daemon::ipc::IpcRequest::Call {
        server: server.to_string(),
        tool: tool.to_string(),
        arguments,
    };
    ipc_roundtrip(req)
}

fn run_ipc_status() -> ExitCode {
    ipc_roundtrip(apohara_lib::daemon::ipc::IpcRequest::Status)
}

fn ipc_roundtrip(req: apohara_lib::daemon::ipc::IpcRequest) -> ExitCode {
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("[APOHARA] error creando runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match rt.block_on(apohara_lib::daemon::ipc::send_request(&req)) {
        Ok(resp) => {
            if let Ok(s) = serde_json::to_string_pretty(&resp) {
                println!("{s}");
            }
            if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("[APOHARA] {e}");
            ExitCode::FAILURE
        }
    }
}
```

Y añadir el arm `Commands::Call`/`Status` al `unreachable!()` del segundo match:

```rust
        Commands::Version | Commands::Hook { .. } | Commands::Call { .. } | Commands::Status => unreachable!(),
```

- [ ] **Step 4: Tests + build**

Run: `cargo test --lib daemon::ipc && cargo build 2>&1 | grep "warning:" || echo "sin warnings"`
Expected: 3 tests de `daemon::ipc` en verde; sin warnings.

- [ ] **Step 5: Verificación manual end-to-end (con `npx`)**

```bash
printf '[[mcp]]\nname="memory"\ncommand="npx"\nargs=["-y","@modelcontextprotocol/server-memory"]\nenabled=true\n' > /tmp/apohara-mcp.toml
./target/debug/apohara daemon --config /tmp/apohara-mcp.toml &
sleep 20
./target/debug/apohara status
./target/debug/apohara call memory read_graph --args '{}'
# sin daemon:
kill -INT %1 2>/dev/null; sleep 1
./target/debug/apohara status; echo "exit=$?"
rm -f /tmp/apohara-mcp.toml
```
Expected:
- `apohara status` → JSON con `{"ok":true,"servers":[{"name":"memory","tools":[...]}]}`.
- `apohara call memory read_graph --args '{}'` → JSON con `{"ok":true,"content":[...],"isError":false}`.
- Sin daemon → `[APOHARA] daemon no está corriendo (corré \`apohara daemon\`); socket: ...` y `exit=1`.

- [ ] **Step 6: Commit**

```bash
git add src/daemon/ipc.rs src/daemon/mod.rs src/main.rs
git commit -m "feat(daemon): IPC por unix socket; apohara call/status" \
  -m "daemon escucha en ~/.apohara/daemon.sock (NDJSON), enruta tools/call al server del registry y responde status (servers+tools). apohara call/status son clientes del socket; sin daemon -> error claro. Shutdown borra el socket y mata los childs." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Verificación final (no requiere commit)

- [ ] **Suite completa:** `cargo test` → todos en verde (los de R1/R2 + protocol(7) + client(5) + ipc(3) nuevos).
- [ ] **Clippy:** `cargo clippy 2>&1 | grep "warning:" || echo "sin warnings"` → sin warnings (los stubs `memory.rs`/`filesystem.rs` que generaban las 2 warnings preexistentes fueron eliminados en T1).
- [ ] **Smoke release:** `cargo build --release && ./target/release/apohara version` → `apohara 1.0.0`.

---

## Cobertura del spec (self-review)

| Requisito spec | Task |
|----------------|------|
| §2.1 build/clippy/test limpios | Verificación final |
| §2.2 protocol round-trip | T1 (tests) |
| §2.3 client handshake/list/call vs mock | T2, T3 |
| §2.4 daemon spawn+inventario+Ctrl-C | T4 |
| §2.5 `apohara call` devuelve resultado | T5 |
| §2.6 `apohara status` lista servers+tools | T5 |
| §2.7 server que falla → excluido, daemon sigue | T4 (`spawn_server` Err → continue) |
| §2.8 `call`/`status` sin daemon → error claro | T5 (`send_request` connect err) |
| §2.9 stubs eliminados; mcp/mod.rs + lib.rs limpios | T1 |
| §5.1 protocol.rs | T1 |
| §5.2 client.rs (lector ignora server-req; pending) | T2 |
| §5.3 daemon spawn/registry/shutdown | T4, T5 |
| §5.4 ipc.rs (socket NDJSON + cliente) | T5 |
| §5.5 CLI daemon/call/status (runtime ad-hoc) | T4, T5 |
| §5.6 limpieza de stubs | T1 |
| §7 casos de test | T1-T3, T5 |