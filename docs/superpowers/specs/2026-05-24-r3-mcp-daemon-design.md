# R3 — Daemon MCP: cliente, orquestación e IPC

> **Fecha:** 2026-05-24 · **Fase:** R3 del roadmap Rust-real · **Estado:** diseño aprobado

## 1. Contexto y problema

`apohara daemon` es un stub. Los módulos `src/mcp/{browser,filesystem,memory,shell,jira,bright_data}.rs`
son MCPs **falsos** (devuelven strings hardcodeados; no hablan con ningún server). La config ya tiene
`[[mcp]]` validada (R1: `command`, `args`, `env` expandido, `is_enabled()`).

R3 implementa un **cliente MCP real** (hand-rolled, JSON-RPC 2.0 sobre stdio) y un **daemon** que
spawnea los MCP servers habilitados, hace el handshake, lista sus tools, y expone invocación de tools
vía un **unix socket** (IPC) para `apohara call`/`status`.

Contrato MCP (spec **2025-06-18**, confirmado): stdio = NDJSON (1 objeto JSON por línea, `\n`, sin
newlines embebidos, UTF-8); handshake `initialize`→response→`notifications/initialized`; `tools/list`
(paginado por `cursor`/`nextCursor`); `tools/call` (`{name,arguments}` → `result.content[]`+`isError`);
stderr = logs (capturar aparte); IDs monotónicos, respuestas posiblemente desordenadas; notifications
= `method` sin `id` (no responder).

## 2. Objetivo y criterios de éxito

Cliente MCP funcional + daemon que orquesta servers + IPC para invocar tools.

**Criterios de éxito verificables:**

1. `cargo build`/`clippy` sin warnings nuevos; `cargo test` en verde.
2. `protocol.rs` hace round-trip serde de los mensajes (initialize, tools/list, tools/call).
3. `client.rs` completa handshake + `tools/list` + `tools/call` contra un **mock en memoria** (`tokio::io::duplex`) en tests.
4. `apohara daemon` spawnea los MCP habilitados, imprime inventario (server → nº tools), escucha en el socket, y hace shutdown limpio con Ctrl-C. (manual, con `npx @modelcontextprotocol/server-memory`)
5. `apohara call <server> <tool> --args '<json>'` devuelve el resultado de la tool vía el daemon. (manual)
6. `apohara status` lista servers conectados + sus tools. (manual)
7. Un server que falla al spawnear/handshake se excluye con log; el daemon sigue con los demás.
8. `apohara call`/`status` sin daemon corriendo → error claro ("daemon no está corriendo").
9. Los 6 stubs MCP falsos eliminados; `mcp/mod.rs` y `lib.rs` limpios.

## 3. Decisiones de diseño

| # | Decisión | Elegido |
|---|----------|---------|
| D1 | Alcance | Daemon (spawn+handshake+list+lifecycle) **+ invocación de tools vía IPC**. |
| D2 | Cliente MCP | **Hand-rolled** sobre tokio + serde_json (sin crate `rmcp`). |
| D3 | Invocación | **A través del daemon** por unix socket; `apohara call`/`status` son clientes del socket. |
| D4 | Daemon | **Foreground** (bloquea, Ctrl-C). Sin daemonizar/systemd/auto-restart (futuro). |
| D5 | Socket | `~/.apohara/daemon.sock`, protocolo NDJSON. Se borra socket stale al arrancar. |
| D6 | Server que falla | Log a stderr + **excluir** del registry; el daemon continúa. |
| D7 | protocolVersion | Mando `2025-06-18`; acepto `2024-11-05`; si difiere y no la soporto → excluyo ese server. |
| D8 | Resultado de tool | Paso `result` MCP crudo (`content` + `isError`); distingo error de protocolo (JSON-RPC `error`) vs de tool (`isError:true`). Sin interpretar tipos de content. |
| D9 | Shutdown | Cerrar stdin del child (EOF) → esperar con timeout → `kill()` (SIGKILL). SIGTERM se omite para no agregar dep (`nix`); aceptable en R3. |
| D10 | Stubs MCP falsos | **Eliminar** `src/mcp/{browser,filesystem,memory,shell,jira,bright_data}.rs` + re-exports. (Aprobado.) |
| D11 | Deps | **Ninguna nueva** (tokio "full" ya trae process/net-unix/signal/sync; serde_json presente). |
| D12 | Cliente genérico | `client.rs` opera sobre `AsyncRead + AsyncWrite` (no atado al proceso) → testeable con `tokio::io::duplex`. |

## 4. Arquitectura y flujo de datos

```
apohara daemon
  ├─ load_config() (R1) → MCP servers habilitados
  ├─ por cada server: spawn child (tokio::process, stdio piped)
  │     ├─ task lector: stdout NDJSON → clasifica (response/notification/server-req) → rutea por id
  │     ├─ task drenaje stderr → logging
  │     └─ McpConnection: initialize → notifications/initialized → tools/list
  │     (falla → log + excluir; D6)
  ├─ registry: HashMap<String, ServerEntry{ conn: Arc<McpConnection>, tools, child }>
  ├─ UnixListener en ~/.apohara/daemon.sock
  │     conexión → leer 1 req NDJSON → {op:call → conn.call_tool / op:status → inventario} → responder
  └─ tokio::select! { ctrl_c → shutdown(todos: cerrar stdin→wait→kill; borrar socket) }

apohara call <server> <tool> --args '<json>'   → conecta socket → {op:"call",...} → imprime result
apohara status                                  → conecta socket → {op:"status"} → imprime inventario
```

Unidades con responsabilidad única: `protocol` (tipos), `client` (un diálogo MCP sobre streams),
`daemon` (orquestación + socket), `ipc` (protocolo del socket, lado cliente y tipos compartidos).

## 5. Diseño de componentes

### 5.1 `src/mcp/protocol.rs` — tipos serde

JSON-RPC saliente + MCP. Tolerante a campos extra (no `deny_unknown_fields`); `#[serde(default)]` en
campos opcionales; `#[serde(rename_all = "camelCase")]` donde aplique.

```rust
// Salientes
struct Request  { jsonrpc: "2.0", id: u64, method: String, params: serde_json::Value }   // serializa con jsonrpc fijo
struct Notification { jsonrpc: "2.0", method: String, params: Option<Value> }

// Entrante (clasificación): line → Incoming
#[derive(Deserialize)]
struct Incoming {
    #[serde(default)] id: Option<serde_json::Value>,     // int|string|null
    #[serde(default)] method: Option<String>,
    #[serde(default)] result: Option<Value>,
    #[serde(default)] error: Option<Value>,
}
// id+result/error & sin method → respuesta;  method sin id → notificación;  method+id → request del server

// MCP
#[serde(rename_all="camelCase")] struct InitializeParams { protocol_version: String, capabilities: Value, client_info: ClientInfo }
struct ClientInfo { name: String, version: String }
#[serde(rename_all="camelCase")] struct InitializeResult { #[serde(default)] protocol_version: String, #[serde(default)] capabilities: Value, #[serde(default)] server_info: Value }
#[serde(rename_all="camelCase")] struct Tool { name: String, #[serde(default)] description: String, #[serde(default)] input_schema: Value }
#[serde(rename_all="camelCase")] struct ToolsListResult { #[serde(default)] tools: Vec<Tool>, #[serde(default)] next_cursor: Option<String> }
#[serde(rename_all="camelCase")] struct CallToolResult { #[serde(default)] content: Value, #[serde(default)] is_error: bool }
```

### 5.2 `src/mcp/client.rs` — cliente MCP genérico

```rust
pub struct McpClient {
    writer: tokio::sync::Mutex<Box<dyn AsyncWrite + Unpin + Send>>,   // async Mutex: se sostiene a través del .await de escritura
    next_id: AtomicU64,
    pending: std::sync::Mutex<HashMap<u64, oneshot::Sender<Result<Value, Value>>>>,  // id → (result|error); lock breve, sin await
}

impl McpClient {
    // Toma read+write halves; spawnea el task lector; devuelve el cliente.
    pub fn start<R: AsyncRead + Unpin + Send + 'static, W: AsyncWrite + Unpin + Send + 'static>(reader: R, writer: W) -> Arc<Self>;

    async fn request(&self, method: &str, params: Value) -> Result<Value, McpError>;  // id, registra oneshot, escribe línea, espera (con timeout)
    async fn notify(&self, method: &str, params: Option<Value>) -> Result<(), McpError>;

    pub async fn initialize(&self, client_name: &str, client_version: &str) -> Result<InitializeResult, McpError>; // initialize + notifications/initialized; valida protocolVersion (D7)
    pub async fn list_tools(&self) -> Result<Vec<Tool>, McpError>;     // pagina con cursor
    pub async fn call_tool(&self, name: &str, arguments: Value) -> Result<CallToolResult, McpError>;
}
```

- **Task lector**: `BufReader::new(reader).lines()`; por línea → `Incoming`; respuesta → `pending.remove(id)` y envía por el oneshot; notification → loggear/ignorar; request del server (ping/sampling) → **loggear e ignorar** (simplificación R3: los servers `@modelcontextprotocol/server-*` no las usan, y así el lector NO necesita el writer → ownership limpio y stdin cerrable en shutdown). Al cerrarse el stream (EOF): fallar todos los pending con error de conexión. El lector solo comparte `pending` (Arc), no el writer.
- **`request`**: serializa con `serde_json::to_string` (compacto) + `\n`, `flush`. Timeout (p.ej. 30s) → error y limpiar pending.
- `McpError`: enum (`Transport`, `Protocol{code,message}`, `Timeout`, `VersionUnsupported`).

### 5.3 `src/daemon/mod.rs` — orquestación

```rust
struct ServerEntry { conn: Arc<McpClient>, tools: Vec<Tool>, child: tokio::process::Child }

pub async fn run(cfg: &Config) -> std::io::Result<()> {
    // por cada mcp habilitado: spawn_server(); si Err → eprintln + continuar (D6)
    // imprimir inventario; bind UnixListener (borrar socket stale); accept loop + ctrl_c en tokio::select!
    // shutdown: drop conns (cierra stdin) → wait timeout → kill; remove socket
}

async fn spawn_server(s: &McpServer) -> Result<ServerEntry, ...> {
    // tokio::process::Command: command/args/envs, stdin/stdout/stderr piped
    // task drena stderr → eprintln "[mcp:<name>] ..."
    // McpClient::start(stdout, stdin); initialize("apohara", VERSION); list_tools()
}
```

El registry vive en `Arc<HashMap<String, ServerEntry>>` (inmutable tras el arranque; `conn` es `Arc` y
sus métodos son `&self`, así que las invocaciones concurrentes del socket comparten la conexión).

### 5.4 `src/daemon/ipc.rs` — protocolo del socket

NDJSON sobre `UnixStream`. Una request → una response → cerrar.

```rust
// Request (cliente → daemon)
{"op":"call","server":"memory","tool":"create_entities","arguments":{...}}
{"op":"status"}
// Response (daemon → cliente)
{"ok":true,"content":<json>,"isError":false}                 // call OK
{"ok":false,"error":"..."}                                   // call/protocolo error
{"ok":true,"servers":[{"name":"memory","tools":["a","b"]}]}  // status
```

Lado cliente (usado por `apohara call`/`status`): conectar a `~/.apohara/daemon.sock`; si falla la
conexión → error claro "daemon no está corriendo (corré `apohara daemon`)". Tipos `IpcRequest`/`IpcResponse`
con serde, compartidos entre daemon y cliente.

### 5.5 CLI (`src/main.rs`)

```rust
Daemon,                                              // ya existe; pasa de stub a daemon::run
Call { server: String, tool: String, #[arg(long)] args: Option<String> },  // args = JSON; default {}
Status,
```
`main()` queda **sync**; las ramas `daemon`/`call`/`status` crean un runtime ad-hoc
(`tokio::runtime::Runtime::new()?.block_on(...)`) — así `version`/`check`/`hook` (sync) no pagan el
costo del runtime. `Call.args` se parsea con `serde_json::from_str` (inválido → error claro; default `{}`).

### 5.6 Limpieza de stubs (D10)

Eliminar `src/mcp/{browser,filesystem,memory,shell,jira,bright_data}.rs`. Reescribir `src/mcp/mod.rs`
a `pub mod protocol; pub mod client;`. Quitar de `lib.rs` la línea
`pub use mcp::{browser, filesystem, memory, shell, jira, bright_data};` y añadir `pub mod daemon;`.

## 6. Fuera de alcance (YAGNI)

- ❌ Daemonización real (fork/pidfile/systemd), auto-restart de servers caídos.
- ❌ Reaccionar a `notifications/tools/list_changed` (se ignora).
- ❌ Interpretar content types ricos (image/audio/resource) — se pasan crudos.
- ❌ Daemon actualizando `state.json`/HUD.
- ❌ SIGTERM (se aproxima con cierre de stdin + SIGKILL; D9).
- ❌ Features de cliente sampling/roots/elicitation (`capabilities: {}`).

## 7. Testing

| Caso | Esperado |
|------|----------|
| protocol: round-trip de Request/InitializeResult/ToolsListResult/CallToolResult | (de)serializa con camelCase correcto |
| protocol: clasificar Incoming (response/notification/server-req) | discrimina por presencia de id/method |
| client: handshake contra mock duplex | initialize devuelve InitializeResult; se envía notifications/initialized |
| client: tools/list paginado (mock con 2 páginas) | concatena ambas páginas |
| client: tools/call (mock) | devuelve CallToolResult con content/isError |
| client: respuesta desordenada (mock responde id 2 antes que id 1) | cada request recibe su resultado |
| client: server-request `ping` (mock) | el cliente responde `{}` |
| client: EOF con request pendiente | el request falla con error de transporte |
| ipc: round-trip de IpcRequest/IpcResponse | serde OK |

Mock server: task sobre el extremo opuesto del `duplex` que lee líneas y responde según método. Manual
end-to-end: `apohara daemon` + `apohara call`/`status` contra `npx @modelcontextprotocol/server-memory`.

## 8. Criterios de aceptación

Los 9 de §2, más: suite de tests de §7 en verde, `cargo clippy` sin warnings nuevos de los módulos de
R3, y `main.rs` cableado (`daemon`/`call`/`status` reales). Hito intermedio (recomendado para el plan):
cliente MCP + daemon que spawnea/lista/vive con Ctrl-C, **antes** de la capa IPC/`call`.
