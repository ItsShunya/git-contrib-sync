use std::collections::BTreeSet;

use git2::{Commit, Repository};

use crate::Result;
use crate::contribution::Contribution;

/// Commits authored with one of `emails`, from every local and remote branch.
/// A commit that is on several branches is only seen once. With `languages`,
/// each one also gets the extensions of the files it changed.
pub fn commits_by(
    repo: &Repository,
    emails: &[String],
    languages: bool,
) -> Result<Vec<Contribution>, git2::Error> {
    let mut revwalk = repo.revwalk()?;
    // Remote branches too, local ones are often behind origin.
    revwalk.push_glob("refs/heads")?;
    revwalk.push_glob("refs/remotes")?;

    let mut commits = Vec::new();
    for oid in revwalk {
        let commit = repo.find_commit(oid?)?;
        let author = commit.author();
        let mine = author
            .email()
            .is_ok_and(|email| emails.iter().any(|e| e.eq_ignore_ascii_case(email)));

        if mine && let Some(mut contribution) = Contribution::from_git_time(author.when()) {
            // A merge only repeats what its branch already changed.
            if languages && commit.parent_count() < 2 {
                contribution.extensions = extensions(repo, &commit)?;
            }
            commits.push(contribution);
        }
    }
    Ok(commits)
}

/// Extensions of the files a commit changed compared to its parent.
fn extensions(repo: &Repository, commit: &Commit) -> Result<BTreeSet<String>, git2::Error> {
    // The first commit has no parent, so it's compared to an empty tree.
    let parent_tree = match commit.parent(0) {
        Ok(parent) => Some(parent.tree()?),
        Err(_) => None,
    };
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&commit.tree()?), None)?;

    let mut extensions = BTreeSet::new();
    for delta in diff.deltas() {
        let extension = delta.new_file().path().and_then(|path| path.extension());
        if let Some(extension) = extension.and_then(|e| e.to_str()) {
            extensions.insert(extension.to_string());
        }
    }
    Ok(extensions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{FORMAT, commit, commit_files};

    #[test]
    fn finds_my_commits_on_all_branches() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let main = "refs/heads/main";
        let remote = "refs/remotes/origin/work";

        commit(&repo, main, "me@example.com", "2024-03-01 00:30 +0200");
        commit(&repo, main, "bob@example.com", "2024-03-02 10:00 +0000");
        commit(&repo, remote, "Me@Example.com", "2024-03-03 18:00 -0500");

        let emails = ["me@example.com".to_string()];
        let mut found: Vec<String> = commits_by(&repo, &emails, false)
            .unwrap()
            .iter()
            .map(|c| c.when.format(FORMAT).to_string())
            .collect();
        found.sort();

        // The offsets are kept: in UTC the first one would be on Feb 29.
        assert_eq!(found, ["2024-03-01 00:30 +0200", "2024-03-03 18:00 -0500"]);
    }

    #[test]
    fn finds_the_extensions_each_commit_changed() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let me = "me@example.com";
        let add = |when, files| commit_files(&repo, "refs/heads/main", me, when, files);

        add("2024-03-01 10:00 +0000", &["main.rs", "Makefile"]);
        add("2024-03-02 10:00 +0000", &["lib.rs", "flake.nix"]);

        let emails = [me.to_string()];
        let mut found: Vec<Vec<String>> = commits_by(&repo, &emails, true)
            .unwrap()
            .into_iter()
            .map(|c| c.extensions.into_iter().collect())
            .collect();
        found.sort();

        // Only what each commit changed, not the whole tree.
        assert_eq!(found, [vec!["nix", "rs"], vec!["rs"]]);
        let off = commits_by(&repo, &emails, false).unwrap();
        assert!(off.iter().all(|c| c.extensions.is_empty()));
    }
}
