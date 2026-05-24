pub mod ipc;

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
}
