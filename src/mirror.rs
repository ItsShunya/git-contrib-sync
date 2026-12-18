use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use git2::build::CheckoutBuilder;
use git2::{Commit, Repository, Signature, Tree};

use crate::config::MirrorConfig;
use crate::contribution::Contribution;
use crate::{Error, Result};

/// Every mirror commit gets the same message, so nothing about the original
/// work ends up on GitHub.
const MESSAGE: &str = "contribution";

/// What a commit adds to each of its contrib.<ext> files.
const LINE: &[u8] = b"contribution\n";

/// Every commit already in the mirror.
pub fn contributions(path: &Path) -> Result<Vec<Contribution>> {
    read(path).map_err(|err| Error::Git {
        path: path.to_path_buf(),
        source: err,
    })
}

/// Adds a commit for each contribution, in order, on top of the mirror's
/// current branch. Nothing is pushed.
pub fn write(mirror: &MirrorConfig, contributions: &[Contribution]) -> Result<()> {
    append(mirror, contributions).map_err(|err| Error::WriteMirror {
        path: mirror.path.clone(),
        source: err,
    })
}

/// Runs `git push` in the mirror. Using git itself means your SSH keys and git
/// settings just work.
pub fn push(path: &Path) -> Result<()> {
    let repo = Repository::open(path).map_err(|err| Error::Git {
        path: path.to_path_buf(),
        source: err,
    })?;
    // Nothing to push yet, and git would fail on it.
    if repo.head().is_err() {
        return Ok(());
    }

    // autoSetupRemote covers a mirror made with git init, which has no
    // upstream branch yet.
    let status = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["-c", "push.autoSetupRemote=true", "push"])
        .status()
        .map_err(|source| Error::RunGit { source })?;
    if !status.success() {
        return Err(Error::Push {
            path: path.to_path_buf(),
        });
    }
    Ok(())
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

fn append(mirror: &MirrorConfig, contributions: &[Contribution]) -> Result<(), git2::Error> {
    let repo = Repository::open(&mirror.path)?;
    // The last commit, or None in a fresh clone of an empty repo.
    let mut parent = repo.head().and_then(|head| head.peel_to_commit()).ok();

    for contribution in contributions {
        let tree = next_tree(&repo, parent.as_ref(), &contribution.extensions)?;
        // Update the files before HEAD moves, so git status stays clean.
        // Safe mode won't overwrite your own changes.
        repo.checkout_tree(tree.as_object(), Some(CheckoutBuilder::new().safe()))?;

        // As committer too, otherwise the commits would also carry today's date.
        let me = Signature::new(&mirror.name, &mirror.email, &contribution.to_git_time())?;
        let parents: Vec<&Commit> = parent.iter().collect();
        let id = repo.commit(Some("HEAD"), &me, &me, MESSAGE, &tree, &parents)?;
        parent = Some(repo.find_commit(id)?);
    }
    Ok(())
}

/// The parent's files plus a line in contrib.<ext> for each extension, so
/// each file grows with the commits in its language.
fn next_tree<'r>(
    repo: &'r Repository,
    parent: Option<&Commit>,
    extensions: &BTreeSet<String>,
) -> Result<Tree<'r>, git2::Error> {
    let parent_tree = match parent {
        Some(commit) => Some(commit.tree()?),
        None => None,
    };
    let mut tree = repo.treebuilder(parent_tree.as_ref())?;

    for extension in extensions {
        let name = format!("contrib.{extension}");
        let mut content = match tree.get(&name)? {
            Some(entry) => repo.find_blob(entry.id())?.content().to_vec(),
            None => Vec::new(),
        };
        content.extend_from_slice(LINE);
        tree.insert(&name, repo.blob(&content)?, 0o100644)?;
    }
    repo.find_tree(tree.write()?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::test_utils::{FORMAT, at, commit};

    fn mirror(path: &Path) -> MirrorConfig {
        MirrorConfig {
            path: path.to_path_buf(),
            name: "Me".to_string(),
            email: "me@example.com".to_string(),
            languages: true,
        }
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
    fn nothing_to_push_without_commits() {
        let tmp = tempfile::tempdir().unwrap();
        Repository::init(tmp.path()).unwrap();
        assert!(push(tmp.path()).is_ok());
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
        let mirror = mirror(tmp.path());

        // First into the empty repo, then on top of that.
        write(&mirror, &[at("2024-03-01 10:00 +0000")]).unwrap();
        let new = [at("2024-03-02 00:30 +0200"), at("2024-03-03 18:00 -0500")];
        write(&mirror, &new).unwrap();

        let head = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(head.message().unwrap(), MESSAGE);
        assert_eq!(head.author().email().unwrap(), "me@example.com");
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
    fn adds_a_line_per_extension() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();

        let mut first = at("2024-03-01 10:00 +0000");
        first.extensions = BTreeSet::from(["rs".to_string()]);
        let mut second = at("2024-03-02 10:00 +0000");
        second.extensions = BTreeSet::from(["nix".to_string(), "rs".to_string()]);
        write(&mirror(tmp.path()), &[first, second]).unwrap();

        let read = |name| fs::read_to_string(tmp.path().join(name)).unwrap();
        assert_eq!(read("contrib.rs").lines().count(), 2);
        assert_eq!(read("contrib.nix").lines().count(), 1);
        assert!(repo.statuses(None).unwrap().is_empty());
    }
}
