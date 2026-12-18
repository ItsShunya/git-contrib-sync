//! Helpers shared by the unit tests.

use chrono::DateTime;
use git2::{Repository, Signature, Time};

use crate::contribution::Contribution;

/// How the tests write times, like "2024-03-01 00:30 +0200".
pub const FORMAT: &str = "%Y-%m-%d %H:%M %z";

/// A contribution at `when`, written like FORMAT.
pub fn at(when: &str) -> Contribution {
    let when = DateTime::parse_from_str(when, FORMAT).unwrap();
    Contribution {
        when,
        extensions: Default::default(),
    }
}

/// Adds an empty commit on top of `branch`, creating it if needed.
pub fn commit(repo: &Repository, branch: &str, email: &str, when: &str) {
    commit_files(repo, branch, email, when, &[]);
}

/// Like `commit`, but also adds `files` to the tree. No folders.
pub fn commit_files(repo: &Repository, branch: &str, email: &str, when: &str, files: &[&str]) {
    let time = DateTime::parse_from_str(when, FORMAT).unwrap();
    let time = Time::new(time.timestamp(), time.offset().local_minus_utc() / 60);
    let author = Signature::new("Test", email, &time).unwrap();

    // A new branch has no parent yet, so this is a list of zero or one.
    let parent = repo.find_reference(branch).and_then(|r| r.peel_to_commit());
    let parents: Vec<_> = parent.iter().collect();

    let parent_tree = parent.as_ref().ok().map(|p| p.tree().unwrap());
    let mut tree = repo.treebuilder(parent_tree.as_ref()).unwrap();
    for file in files {
        // The time as content, so the file changes even if it was there.
        let blob = repo.blob(when.as_bytes()).unwrap();
        tree.insert(file, blob, 0o100644).unwrap();
    }
    let tree = repo.find_tree(tree.write().unwrap()).unwrap();

    repo.commit(Some(branch), &author, &author, "test", &tree, &parents)
        .unwrap();
}
