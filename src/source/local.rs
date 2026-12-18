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
    /// Skipped if it's under `root`, its commits are only copies.
    pub mirror: PathBuf,
}

impl Source for LocalSource {
    fn contributions(&self) -> Result<Vec<Contribution>> {
        let mut contributions = Vec::new();
        for path in discover::find_repos(&self.root, self.max_depth)? {
            if path == self.mirror {
                continue;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::commit;

    #[test]
    fn skips_the_mirror() {
        let tmp = tempfile::tempdir().unwrap();
        let main = "refs/heads/main";
        for name in ["work", "mirror"] {
            let repo = Repository::init(tmp.path().join(name)).unwrap();
            commit(&repo, main, "me@example.com", "2024-03-01 10:00 +0000");
        }

        let source = LocalSource {
            root: tmp.path().to_path_buf(),
            max_depth: 1,
            skip_hosts: Vec::new(),
            author_emails: vec!["me@example.com".to_string()],
            languages: false,
            mirror: tmp.path().join("mirror"),
        };
        assert_eq!(source.contributions().unwrap().len(), 1);
    }
}
