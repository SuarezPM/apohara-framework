use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "apohara")]
#[command(about = "APOHARA Framework - Agentic Pipeline Orchestration", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Daemon {
        #[arg(short, long)]
        config: Option<String>,
    },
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

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Daemon { config } => {
            println!("Starting APOHARA daemon with config: {:?}", config);
            // TODO: Implement daemon loop
            ExitCode::SUCCESS
        }
        Commands::Run { plan, skill } => {
            println!("Running with plan: {:?}, skill: {:?}", plan, skill);
            // TODO: Implement run execution
            ExitCode::SUCCESS
        }
        Commands::Shell { agent } => {
            println!("Starting shell with agent: {:?}", agent);
            // TODO: Implement interactive shell
            ExitCode::SUCCESS
        }
        Commands::Plan { file } => {
            println!("Planning from file: {:?}", file);
            // TODO: Implement plan execution
            ExitCode::SUCCESS
        }
        Commands::Version => {
            println!("apohara {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
    }
}