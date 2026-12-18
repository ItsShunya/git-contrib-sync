use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, Result};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub mirror: MirrorConfig,
    /// Commits authored with any of these emails count as yours.
    pub author_emails: Vec<String>,
    pub sources: Vec<SourceConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorConfig {
    /// Local clone of the repo the commits get written to.
    pub path: PathBuf,
    /// Author of the mirror commits.
    pub name: String,
    pub email: String,
    /// Copy the extensions of the code files each commit changed.
    #[serde(default)]
    pub languages: bool,
}

/// One `[[sources]]` entry. `kind` picks the variant.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum SourceConfig {
    /// Git repos already cloned somewhere under `root`.
    Local {
        root: PathBuf,
        #[serde(default = "default_max_depth")]
        max_depth: usize,
        /// Repos with a remote on one of these hosts are skipped. Their
        /// commits are already on GitHub, so syncing them would count twice.
        #[serde(default = "default_skip_hosts")]
        skip_hosts: Vec<String>,
    },
}

fn default_max_depth() -> usize {
    2
}

fn default_skip_hosts() -> Vec<String> {
    vec!["github.com".to_string()]
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text = fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;

        let mut config: Config = toml::from_str(&text).map_err(|source| Error::ParseConfig {
            path: path.to_path_buf(),
            source,
        })?;

        // serde keeps paths as written, so `~` has to be expanded by hand.
        config.mirror.path = expand_tilde(&config.mirror.path);
        for source in &mut config.sources {
            match source {
                SourceConfig::Local { root, .. } => *root = expand_tilde(root),
            }
        }

        Ok(config)
    }
}

/// `~/.config/git-contrib-sync/config.toml` on Linux.
pub fn default_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().ok_or(Error::NoConfigDir)?;
    Ok(dir.join("git-contrib-sync").join("config.toml"))
}

/// Turns `~/foo` into `/home/you/foo`. Other paths are left alone.
fn expand_tilde(path: &Path) -> PathBuf {
    match (path.strip_prefix("~"), dirs::home_dir()) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_parses() {
        let text = include_str!("../config.example.toml");
        toml::from_str::<Config>(text).unwrap();
    }

    #[test]
    fn local_source_defaults() {
        let text = r#"
            author_emails = ["me@example.com"]

            [mirror]
            path = "/tmp/mirror"
            name = "Me"
            email = "me@example.com"

            [[sources]]
            kind = "local"
            root = "/tmp/repos"
        "#;
        let config: Config = toml::from_str(text).unwrap();

        let SourceConfig::Local {
            max_depth,
            skip_hosts,
            ..
        } = &config.sources[0];
        assert_eq!(*max_depth, 2);
        assert_eq!(skip_hosts, &["github.com"]);
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let text = r#"
            author_email = ["me@example.com"]
            sources = []

            [mirror]
            path = "/tmp/mirror"
            name = "Me"
            email = "me@example.com"
        "#;
        assert!(toml::from_str::<Config>(text).is_err());
    }

    #[test]
    fn tilde_is_expanded() {
        let home = dirs::home_dir().unwrap();
        assert_eq!(expand_tilde(Path::new("~/repos")), home.join("repos"));
        assert_eq!(
            expand_tilde(Path::new("/tmp/repos")),
            Path::new("/tmp/repos")
        );
    }
}
