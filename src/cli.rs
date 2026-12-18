use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// Config file [default: ~/.config/git-contrib-sync/config.toml,
    /// %APPDATA%\git-contrib-sync\config.toml on Windows]
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show what would be written to the mirror, without writing anything
    Plan,
    /// Write the new commits to the mirror
    Sync {
        /// Push the mirror afterwards, even if nothing new was written
        #[arg(long)]
        push: bool,
    },
}
