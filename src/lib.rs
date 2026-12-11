pub mod cli;
pub mod config;
mod error;

pub use error::{Error, Result};

use cli::{Cli, Command};
use config::Config;

pub fn run(cli: Cli) -> Result<()> {
    let path = match cli.config {
        Some(path) => path,
        None => config::default_path()?,
    };
    let config = Config::load(&path)?;

    match cli.command {
        // For now plan only shows the config it read.
        Command::Plan => println!("{config:#?}"),
    }

    Ok(())
}
