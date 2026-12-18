pub mod cli;
pub mod config;
pub mod contribution;
mod error;
mod languages;
pub mod mirror;
pub mod plan;
pub mod source;
#[cfg(test)]
mod test_utils;

pub use error::{Error, Result};

use cli::{Cli, Command};
use config::Config;
use contribution::Contribution;

pub fn run(cli: Cli) -> Result<()> {
    let path = match cli.config {
        Some(path) => path,
        None => config::default_path()?,
    };
    let config = Config::load(&path)?;
    // stderr, so piping the output of plan only gets the plan itself.
    eprintln!("config: {}", path.display());

    match cli.command {
        Command::Plan => {
            show_plan(&config)?;
        }
        Command::Sync { push } => {
            let new = show_plan(&config)?;
            if !new.is_empty() {
                mirror::write(&config.mirror, &new)?;
                println!("written to {}", config.mirror.path.display());
            }
            // Even with nothing new, so a push that failed last time goes out.
            if push {
                mirror::push(&config.mirror.path)?;
            } else if !new.is_empty() {
                println!("push it, or use --push, to update your graph");
            }
        }
    }

    Ok(())
}

/// Prints the contributions that aren't in the mirror yet and returns them.
fn show_plan(config: &Config) -> Result<Vec<Contribution>> {
    // Mirror first, so a wrong path fails before the slow scan of every repo.
    let in_mirror = mirror::contributions(&config.mirror.path)?;
    let mut found = Vec::new();
    for source in source::from_config(config) {
        found.extend(source.contributions()?);
    }

    let new = plan::new_contributions(&found, &in_mirror);
    let per_day = plan::per_day(&new);

    for (day, count) in &per_day {
        println!("{day}  {count}");
    }

    // Empty unless `languages` is on.
    let languages: Vec<String> = plan::per_language(&new)
        .iter()
        .map(|(extension, count)| format!("{extension} {count}"))
        .collect();
    if !languages.is_empty() {
        println!("languages: {}", languages.join(", "));
    }

    println!(
        "{} commits found, {} new on {} days",
        found.len(),
        new.len(),
        per_day.len()
    );
    Ok(new)
}
