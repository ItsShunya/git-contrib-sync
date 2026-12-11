use clap::Parser;
use git_contrib_sync::cli::Cli;

// anyhow is only used here, to print the error and its causes nicely on exit.
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    git_contrib_sync::run(cli)?;
    Ok(())
}
