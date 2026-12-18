mod discover;
mod history;

use std::path::{Path, PathBuf};

use git2::Repository;

use crate::contribution::Contribution;
use crate::source::Source;
use crate::{Error, Result};

/// Git repos already cloned somewhere under `root`.
pub struct LocalSource {
    pub root: PathBuf,
    pub max_depth: usize,
    pub skip_hosts: Vec<String>,
    pub author_emails: Vec<String>,
    pub languages: bool,
}

impl Source for LocalSource {
    fn contributions(&self) -> Result<Vec<Contribution>> {
        let mut contributions = Vec::new();
        for path in discover::find_repos(&self.root, self.max_depth)? {
            let commits = self
                .read_repo(&path)
                .map_err(|err| Error::Git { path, source: err })?;
            contributions.extend(commits);
        }
        Ok(contributions)
    }
}

impl LocalSource {
    /// Your commits in one repo, or none if it has a remote on a skipped host.
    fn read_repo(&self, path: &Path) -> Result<Vec<Contribution>, git2::Error> {
        let repo = Repository::open(path)?;
        if discover::has_remote_on(&repo, &self.skip_hosts)? {
            return Ok(Vec::new());
        }
        history::commits_by(&repo, &self.author_emails, self.languages)
    }
}
