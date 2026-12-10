use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Check {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
}

pub fn parse_args() -> Cli {
    Cli::parse()
}
