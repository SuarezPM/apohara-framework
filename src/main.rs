use apohara_lib::config::{load_config, resolve_config_path, Config, ConfigError};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "apohara")]
#[command(about = "APOHARA Framework - Agentic Pipeline Orchestration", long_about = None)]
struct Cli {
    /// Ruta explícita a apohara.toml (override del descubrimiento por cascada)
    #[arg(long, global = true)]
    config: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Carga y valida la config, imprime un resumen
    Check,
    /// Procesa un evento de hook de Claude Code (lee el JSON por stdin)
    Hook {
        /// session-start | pre-tool | post-tool | notification
        event: String,
    },
    /// Invoca una tool de un server vía el daemon
    Call {
        server: String,
        tool: String,
        #[arg(long)]
        args: Option<String>,
    },
    /// Lista los servers y tools que tiene el daemon
    Status,
    /// Gestiona un run RALPH (modo AFK) sobre un plan con checkboxes
    Ralph {
        #[command(subcommand)]
        action: RalphAction,
    },
    /// Renderiza la statusline de Claude Code (lee el JSON por stdin)
    Statusline,
    Daemon,
    Run {
        #[arg(short, long)]
        plan: Option<String>,
        #[arg(short, long)]
        skill: Option<String>,
    },
    Shell {
        #[arg(short, long)]
        agent: Option<String>,
    },
    Plan {
        #[arg(short, long)]
        file: Option<String>,
    },
    Version,
}

#[derive(Subcommand)]
enum RalphAction {
    /// Inicia un run desde un plan (.md con checkboxes - [ ])
    Start { plan: String },
    /// Muestra el progreso del run actual
    Status,
    /// Marca una tarea como hecha (n, o la primera pendiente)
    Done { n: Option<usize> },
    /// Marca una tarea como bloqueada
    Block { n: usize, reason: String },
}

fn resolve_and_load(config: Option<&str>) -> Result<(PathBuf, Config), ConfigError> {
    let path = resolve_config_path(config)?;
    let cfg = load_config(&path)?;
    Ok((path, cfg))
}

fn print_summary(path: &Path, cfg: &Config) {
    let enabled = cfg.mcp.iter().filter(|m| m.is_enabled()).count();
    let disabled = cfg.mcp.len() - enabled;
    let log_level = cfg.framework.log_level.as_deref().unwrap_or("none");
    let dirs = cfg.skills.directories.clone().unwrap_or_default();
    let default_agent = cfg.agents.default.as_deref().unwrap_or("none");
    let agent_type = cfg.agents.r#type.as_deref().unwrap_or("none");
    println!("[APOHARA] config OK ({})", path.display());
    println!(
        " framework: {} v{}  log_level={}",
        cfg.framework.name, cfg.framework.version, log_level
    );
    println!(" mcp: {enabled} habilitados, {disabled} deshabilitados");
    println!(" skills dirs: {dirs:?}");
    println!(" agent default: {default_agent} ({agent_type})");
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // `version` y `hook` no exigen una config válida.
    match &cli.command {
        Commands::Version => {
            println!("apohara {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Commands::Hook { event } => {
            return run_hook(event, cli.config.as_deref());
        }
        Commands::Call { server, tool, args } => {
            return run_ipc_call(server, tool, args.as_deref());
        }
        Commands::Status => {
            return run_ipc_status();
        }
        Commands::Ralph { action } => {
            return run_ralph(action, cli.config.as_deref());
        }
        Commands::Statusline => {
            return run_statusline();
        }
        _ => {}
    }

    let (path, cfg) = match resolve_and_load(cli.config.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[APOHARA] error: {e}");
            return ExitCode::FAILURE;
        }
    };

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
        Commands::Version
        | Commands::Hook { .. }
        | Commands::Call { .. }
        | Commands::Status
        | Commands::Ralph { .. }
        | Commands::Statusline => unreachable!(),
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

/// Lee el JSON del statusLine por stdin y dibuja la barra. Siempre exit 0 (fail-safe).
fn run_statusline() -> ExitCode {
    use apohara_lib::ralph::{ralph_state_path, RalphState};
    use apohara_lib::statusline::{render, StatusInput};
    use std::io::Read;
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let input: StatusInput = serde_json::from_str(&stdin).unwrap_or_default();
    let base = if input.cwd.is_empty() { ".".to_string() } else { input.cwd.clone() };
    let ralph =
        RalphState::load_at(&ralph_state_path(std::path::Path::new(&base))).map(|s| s.progress());
    println!("{}", render(&input, ralph));
    ExitCode::SUCCESS
}

fn ralph_log(base: &std::path::Path, action: &str, detail: &str) {
    use std::io::Write;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let log = base.join(".plans").join("RALPH-LOG.md");
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let header_needed = !log.exists();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
        if header_needed {
            let _ = writeln!(
                f,
                "# RALPH Log\n\n| Timestamp | Action | Result |\n|-----------|--------|--------|"
            );
        }
        let _ = writeln!(f, "| {ts} | {action} | {detail} |");
    }
}

fn run_ralph(action: &RalphAction, config: Option<&str>) -> ExitCode {
    use apohara_lib::ralph::{extract_checkboxes, ralph_state_path, RalphState, TaskStatus};
    let base = std::path::Path::new(".");
    let path = ralph_state_path(base);

    match action {
        RalphAction::Start { plan } => {
            let md = match std::fs::read_to_string(plan) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("[APOHARA] no pude leer {plan}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let tasks = extract_checkboxes(&md);
            if tasks.is_empty() {
                eprintln!("[APOHARA] el plan no tiene checkboxes `- [ ]`");
                return ExitCode::FAILURE;
            }
            let max_iterations = resolve_and_load(config)
                .map(|(_, c)| c.ralph.max_iterations)
                .unwrap_or(50);
            let state = RalphState {
                plan_path: plan.clone(),
                tasks,
                block_count: 0,
                max_iterations,
            };
            if let Err(e) = state.save_at(&path) {
                eprintln!("[APOHARA] no pude guardar estado: {e}");
                return ExitCode::FAILURE;
            }
            let (done, total) = state.progress();
            println!("[APOHARA] RALPH: {total} tareas ({done} ya hechas). Estado: {}", path.display());
            ExitCode::SUCCESS
        }
        RalphAction::Status => match RalphState::load_at(&path) {
            None => {
                println!("[APOHARA] no hay run RALPH activo");
                ExitCode::SUCCESS
            }
            Some(s) => {
                let (done, total) = s.progress();
                println!("[APOHARA] RALPH {done}/{total} hechas, {} pendientes", s.pending_count());
                if let Some((i, task)) = s.next_pending() {
                    println!(" siguiente: #{i} {}", task.text);
                }
                for (i, task) in s.tasks.iter().enumerate() {
                    if let TaskStatus::Blocked(r) = &task.status {
                        println!(" bloqueada #{i}: {} ({r})", task.text);
                    }
                }
                ExitCode::SUCCESS
            }
        },
        RalphAction::Done { n } => {
            let mut s = match RalphState::load_at(&path) {
                Some(s) => s,
                None => {
                    eprintln!("[APOHARA] no hay run RALPH activo");
                    return ExitCode::FAILURE;
                }
            };
            match s.mark_done(*n) {
                Ok(idx) => {
                    let text = s.tasks[idx].text.clone();
                    let _ = s.save_at(&path);
                    ralph_log(base, &format!("done #{idx}"), &text);
                    let (done, total) = s.progress();
                    println!("[APOHARA] tarea #{idx} hecha ({done}/{total})");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("[APOHARA] {e}");
                    ExitCode::FAILURE
                }
            }
        }
        RalphAction::Block { n, reason } => {
            let mut s = match RalphState::load_at(&path) {
                Some(s) => s,
                None => {
                    eprintln!("[APOHARA] no hay run RALPH activo");
                    return ExitCode::FAILURE;
                }
            };
            match s.mark_blocked(*n, reason.clone()) {
                Ok(()) => {
                    let text = s.tasks[*n].text.clone();
                    let _ = s.save_at(&path);
                    ralph_log(base, &format!("block #{n}"), &format!("{text} — {reason}"));
                    println!("[APOHARA] tarea #{n} bloqueada");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("[APOHARA] {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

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

/// Lee stdin, ejecuta el hook y SIEMPRE sale 0 (fail-safe: un hook no debe romper la sesión).
fn run_hook(event: &str, config: Option<&str>) -> ExitCode {
    use std::io::Read;
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let cfg = resolve_and_load(config).map(|(_, c)| c).unwrap_or_default();
    // Fail-safe: solo imprime si hay salida; Ok(None)/Err se ignoran.
    if let Ok(Some(out)) = apohara_lib::hooks::run(event, &stdin, &cfg) {
        println!("{out}");
    }
    ExitCode::SUCCESS
}
