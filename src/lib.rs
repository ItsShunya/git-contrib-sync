pub mod cli;
pub mod config;
pub mod contribution;
mod error;
pub mod source;

pub use error::{Error, Result};

use std::collections::BTreeMap;

use chrono::NaiveDate;

use cli::{Cli, Command};
use config::Config;

pub fn run(cli: Cli) -> Result<()> {
    let path = match cli.config {
        Some(path) => path,
        None => config::default_path()?,
    };
    let config = Config::load(&path)?;
    // stderr, so piping the output of plan only gets the plan itself.
    eprintln!("config: {}", path.display());

    match cli.command {
        Command::Plan => plan(&config)?,
    }

    Ok(())
}

// For now plan shows every commit found, without comparing with the mirror.
fn plan(config: &Config) -> Result<()> {
    let mut contributions = Vec::new();
    for source in source::from_config(config) {
        contributions.extend(source.contributions()?);
    }

    // A BTreeMap keeps the days sorted. date_naive() is the day in the
    // commit's own timezone.
    let mut per_day: BTreeMap<NaiveDate, usize> = BTreeMap::new();
    for contribution in &contributions {
        *per_day.entry(contribution.when.date_naive()).or_default() += 1;
    }

    for (day, count) in &per_day {
        println!("{day}  {count}");
    }
    println!("{} commits on {} days", contributions.len(), per_day.len());
    Ok(())
}
