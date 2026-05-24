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
