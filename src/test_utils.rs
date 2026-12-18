//! Helpers shared by the unit tests.

use chrono::DateTime;
use git2::{Repository, Signature, Time};

use crate::contribution::Contribution;

/// How the tests write times, like "2024-03-01 00:30 +0200".
pub const FORMAT: &str = "%Y-%m-%d %H:%M %z";

/// A contribution at `when`, written like FORMAT.
pub fn at(when: &str) -> Contribution {
    let when = DateTime::parse_from_str(when, FORMAT).unwrap();
    Contribution { when }
}

/// Adds an empty commit on top of `branch`, creating it if needed.
pub fn commit(repo: &Repository, branch: &str, email: &str, when: &str) {
    let when = DateTime::parse_from_str(when, FORMAT).unwrap();
    let time = Time::new(when.timestamp(), when.offset().local_minus_utc() / 60);
    let author = Signature::new("Test", email, &time).unwrap();

    let tree_id = repo.treebuilder(None).unwrap().write().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();

    // A new branch has no parent yet, so this is a list of zero or one.
    let parent = repo.find_reference(branch).and_then(|r| r.peel_to_commit());
    let parents: Vec<_> = parent.iter().collect();

    repo.commit(Some(branch), &author, &author, "test", &tree, &parents)
        .unwrap();
}
