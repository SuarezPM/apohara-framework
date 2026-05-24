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

    // `version` no necesita config.
    if let Commands::Version = cli.command {
        println!("apohara {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let (path, cfg) = match resolve_and_load(cli.config.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[APOHARA] error: {e}");
            return ExitCode::FAILURE;
        }
    };

    match cli.command {
        Commands::Check => print_summary(&path, &cfg),
        Commands::Daemon => println!("[APOHARA] config OK. daemon: no implementado aún (R2+)"),
        Commands::Run { .. } => println!("[APOHARA] config OK. run: no implementado aún (R2+)"),
        Commands::Shell { .. } => println!("[APOHARA] config OK. shell: no implementado aún (R2+)"),
        Commands::Plan { .. } => println!("[APOHARA] config OK. plan: no implementado aún (R2+)"),
        Commands::Version => unreachable!(),
    }
    ExitCode::SUCCESS
}
