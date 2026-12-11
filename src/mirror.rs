use std::path::Path;

use git2::Repository;

use crate::contribution::Contribution;
use crate::{Error, Result};

/// Every commit already in the mirror.
pub fn contributions(path: &Path) -> Result<Vec<Contribution>> {
    read(path).map_err(|err| Error::Git {
        path: path.to_path_buf(),
        source: err,
    })
}

fn read(path: &Path) -> Result<Vec<Contribution>, git2::Error> {
    let repo = Repository::open(path)?;
    let mut revwalk = repo.revwalk()?;
    // Unlike push_head(), this also works on a mirror with no commits yet.
    revwalk.push_glob("refs/heads")?;

    let mut contributions = Vec::new();
    for oid in revwalk {
        let commit = repo.find_commit(oid?)?;
        if let Some(contribution) = Contribution::from_git_time(commit.author().when()) {
            contributions.push(contribution);
        }
    }
    Ok(contributions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::commit;

    #[test]
    fn reads_the_commits_already_there() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        assert!(contributions(tmp.path()).unwrap().is_empty());

        let main = "refs/heads/main";
        commit(&repo, main, "me@example.com", "2024-03-01 10:00 +0100");
        commit(&repo, main, "me@example.com", "2024-03-02 10:00 +0100");
        assert_eq!(contributions(tmp.path()).unwrap().len(), 2);
    }

    #[test]
    fn missing_mirror_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(contributions(&tmp.path().join("nope")).is_err());
    }
}
