mod discover;
mod history;

use std::path::{Path, PathBuf};

use git2::Repository;

use crate::contribution::Contribution;
use crate::error::warn;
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
            // One broken repo shouldn't stop the others from syncing.
            match self.read_repo(&path) {
                Ok(commits) => contributions.extend(commits),
                Err(err) => warn(&Error::Git { path, source: err }),
            }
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
    use std::fs;

    use super::*;
    use crate::test_utils::commit;

    /// A source for `root`, with the mirror at `root/mirror`.
    fn source(root: &Path) -> LocalSource {
        LocalSource {
            root: root.to_path_buf(),
            max_depth: 1,
            skip_hosts: Vec::new(),
            author_emails: vec!["me@example.com".to_string()],
            languages: false,
            mirror: root.join("mirror"),
        }
    }

    /// A repo at `root/name` with one commit of mine.
    fn add_repo(root: &Path, name: &str) {
        let repo = Repository::init(root.join(name)).unwrap();
        let main = "refs/heads/main";
        commit(&repo, main, "me@example.com", "2024-03-01 10:00 +0000");
    }

    #[test]
    fn skips_the_mirror() {
        let tmp = tempfile::tempdir().unwrap();
        add_repo(tmp.path(), "work");
        add_repo(tmp.path(), "mirror");
        assert_eq!(source(tmp.path()).contributions().unwrap().len(), 1);
    }

    #[test]
    fn skips_repos_it_cant_read() {
        let tmp = tempfile::tempdir().unwrap();
        add_repo(tmp.path(), "work");
        // Looks like a repo, but git can't open it.
        fs::create_dir_all(tmp.path().join("broken/.git")).unwrap();
        assert_eq!(source(tmp.path()).contributions().unwrap().len(), 1);
    }
}
