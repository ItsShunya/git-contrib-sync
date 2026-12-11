pub mod cli;
pub mod config;
mod error;
pub mod source;

pub use error::{Error, Result};

use cli::{Cli, Command};
use config::{Config, SourceConfig};
use source::local;

pub fn run(cli: Cli) -> Result<()> {
    let path = match cli.config {
        Some(path) => path,
        None => config::default_path()?,
    };
    let config = Config::load(&path)?;

    match cli.command {
        Command::Plan => plan(&config)?,
    }

    Ok(())
}

// For now plan only counts the repos each source would read.
fn plan(config: &Config) -> Result<()> {
    for source in &config.sources {
        match source {
            SourceConfig::Local {
                root,
                max_depth,
                skip_hosts,
            } => {
                let repos = local::find_repos(root, *max_depth)?;
                let mut skipped = 0;
                for repo in &repos {
                    if local::has_remote_on(repo, skip_hosts)? {
                        skipped += 1;
                    }
                }
                println!(
                    "{}: {} repos found, {} skipped, {} to read",
                    root.display(),
                    repos.len(),
                    skipped,
                    repos.len() - skipped
                );
            }
        }
    }
    Ok(())
}
