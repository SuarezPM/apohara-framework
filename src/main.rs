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
        Commands::Version | Commands::Hook { .. } | Commands::Call { .. } | Commands::Status => {
            unreachable!()
        }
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
