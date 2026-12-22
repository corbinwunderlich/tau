use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Starts an interactive environment
    Repl,
    /// Checks files for errors
    Check {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

pub fn parse_args() -> Cli {
    Cli::parse()
}
