pub mod local;

use crate::Result;
use crate::config::{Config, SourceConfig};
use crate::contribution::Contribution;
use local::LocalSource;

/// Somewhere your commits come from. Only local clones for now.
pub trait Source {
    fn contributions(&self) -> Result<Vec<Contribution>>;
}

/// One source for each `[[sources]]` entry in the config.
pub fn from_config(config: &Config) -> Vec<Box<dyn Source>> {
    let mut sources: Vec<Box<dyn Source>> = Vec::new();
    for entry in &config.sources {
        let source: Box<dyn Source> = match entry {
            SourceConfig::Local {
                root,
                max_depth,
                skip_hosts,
            } => Box::new(LocalSource {
                root: root.clone(),
                max_depth: *max_depth,
                skip_hosts: skip_hosts.clone(),
                author_emails: config.author_emails.clone(),
                languages: config.mirror.languages,
                mirror: config.mirror.path.clone(),
            }),
        };
        sources.push(source);
    }
    sources
}
