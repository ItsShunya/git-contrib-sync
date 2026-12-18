use std::path::Path;

use git2::{Commit, ConfigLevel, Repository, Signature};

use crate::contribution::Contribution;
use crate::{Error, Result};

/// Every mirror commit gets the same message, so nothing about the original
/// work ends up on GitHub.
const MESSAGE: &str = "contribution";

/// Every commit already in the mirror.
pub fn contributions(path: &Path) -> Result<Vec<Contribution>> {
    read(path).map_err(|err| Error::Git {
        path: path.to_path_buf(),
        source: err,
    })
}

/// Adds an empty commit for each contribution, in order, on top of the
/// mirror's current branch. Nothing is pushed.
pub fn write(path: &Path, contributions: &[Contribution]) -> Result<()> {
    append(path, contributions).map_err(|err| Error::WriteMirror {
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

fn append(path: &Path, contributions: &[Contribution]) -> Result<(), git2::Error> {
    let repo = Repository::open(path)?;
    // Only the mirror's own config. The global one often has your work email,
    // which shouldn't end up on GitHub.
    let config = repo.config()?.open_level(ConfigLevel::Local)?;
    let name = config.get_string("user.name")?;
    let email = config.get_string("user.email")?;

    // The last commit, or None in a fresh clone of an empty repo.
    let mut parent = repo.head().and_then(|head| head.peel_to_commit()).ok();
    // Every commit keeps the files as they are, like git commit --allow-empty.
    let tree = match &parent {
        Some(commit) => commit.tree()?,
        None => repo.find_tree(repo.treebuilder(None)?.write()?)?,
    };

    for contribution in contributions {
        // As committer too, otherwise the commits would also carry today's date.
        let me = Signature::new(&name, &email, &contribution.to_git_time())?;
        let parents: Vec<&Commit> = parent.iter().collect();
        let id = repo.commit(Some("HEAD"), &me, &me, MESSAGE, &tree, &parents)?;
        parent = Some(repo.find_commit(id)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{FORMAT, at, commit};

    fn set_identity(repo: &Repository) {
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "Me").unwrap();
        config.set_str("user.email", "me@example.com").unwrap();
    }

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

    #[test]
    fn writes_one_commit_per_contribution() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        set_identity(&repo);

        // First into the empty repo, then on top of that.
        write(tmp.path(), &[at("2024-03-01 10:00 +0000")]).unwrap();
        let new = [at("2024-03-02 00:30 +0200"), at("2024-03-03 18:00 -0500")];
        write(tmp.path(), &new).unwrap();

        let head = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(head.message().unwrap(), MESSAGE);
        assert_eq!(head.committer().when(), head.author().when());

        let mut times: Vec<String> = contributions(tmp.path())
            .unwrap()
            .iter()
            .map(|c| c.when.format(FORMAT).to_string())
            .collect();
        times.sort();
        assert_eq!(
            times,
            [
                "2024-03-01 10:00 +0000",
                "2024-03-02 00:30 +0200",
                "2024-03-03 18:00 -0500"
            ]
        );
    }

    #[test]
    fn ignores_the_global_identity() {
        let tmp = tempfile::tempdir().unwrap();
        Repository::init(tmp.path()).unwrap();
        assert!(write(tmp.path(), &[at("2024-03-02 10:00 +0000")]).is_err());
    }
}
