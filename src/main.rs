mod ai;
mod config;
mod parser;
mod patcher;
mod sentry;
mod ui;
mod watcher;
mod workflow;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

use crate::config::Settings;
use crate::workflow::engine::{AnalyzeInput, Engine, FixOptions};

#[derive(Debug, Parser)]
#[command(name = "triage")]
#[command(about = "From error to fix without leaving your terminal.", long_about = None)]
struct Cli {
    #[arg(short, long, default_value = "triage.toml")]
    config: PathBuf,

    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Check local configuration and provider availability.
    Doctor,
    /// Parse a log file or stdin and print the detected error context.
    Analyze {
        #[arg(short, long)]
        file: Option<PathBuf>,
    },
    /// Watch a log file and analyze new errors as they appear.
    Watch {
        #[arg(short, long)]
        file: PathBuf,
    },
    /// Generate a fix proposal from a log file or stdin.
    Fix {
        #[arg(short, long)]
        file: Option<PathBuf>,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        verify: bool,
        #[arg(long)]
        commit: bool,
        #[arg(long)]
        yes: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    let settings = Settings::load(&cli.config)?;
    let engine = Engine::new(settings);

    match cli.command {
        None => {
            engine.welcome();
            Ok(())
        }
        Some(Commands::Doctor) => engine.doctor().await,
        Some(Commands::Analyze { file }) => {
            engine
                .analyze(AnalyzeInput::from_optional_file(file))
                .await?;
            Ok(())
        }
        Some(Commands::Watch { file }) => engine.watch(file).await,
        Some(Commands::Fix {
            file,
            apply,
            verify,
            commit,
            yes,
        }) => {
            engine
                .fix(
                    AnalyzeInput::from_optional_file(file),
                    FixOptions {
                        apply,
                        verify,
                        commit,
                        assume_yes: yes,
                    },
                )
                .await
        }
    }
}

fn init_tracing(verbose: bool) {
    let default = if verbose { "debug" } else { "warn" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}
