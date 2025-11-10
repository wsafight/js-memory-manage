mod analyzer;
mod cli;
mod commands;
mod detector;
mod optimizer;
mod reporter;
mod utils;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use commands::{run_analyze, run_detect, run_optimize, run_report};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Analyze { path, verbose } => {
            run_analyze(path, *verbose)?;
        }

        Commands::Detect { path } => {
            run_detect(path)?;
        }

        Commands::Report { format, output } => {
            run_report(format, output.clone())?;
        }

        Commands::Optimize { path } => {
            run_optimize(path)?;
        }
    }

    Ok(())
}
