use chrono::{DateTime, FixedOffset};
use git2::{Repository, Time};

use crate::Result;
use crate::contribution::Contribution;

/// Commits authored with one of `emails`, from every local and remote branch.
/// A commit that is on several branches is only seen once.
pub fn commits_by(repo: &Repository, emails: &[String]) -> Result<Vec<Contribution>, git2::Error> {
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

        if mine && let Some(when) = to_datetime(author.when()) {
            commits.push(Contribution { when });
        }
    }
    Ok(commits)
}

/// git keeps a time as seconds since 1970 plus the UTC offset in minutes.
/// Only a broken commit would have values chrono can't handle.
fn to_datetime(time: Time) -> Option<DateTime<FixedOffset>> {
    let offset = FixedOffset::east_opt(time.offset_minutes() * 60)?;
    let utc = DateTime::from_timestamp(time.seconds(), 0)?;
    Some(utc.with_timezone(&offset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use git2::Signature;

    const FORMAT: &str = "%Y-%m-%d %H:%M %z";

    /// Adds an empty commit on top of `branch`, creating it if needed.
    fn commit(repo: &Repository, branch: &str, email: &str, when: &str) {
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
        let mut found: Vec<String> = commits_by(&repo, &emails)
            .unwrap()
            .iter()
            .map(|c| c.when.format(FORMAT).to_string())
            .collect();
        found.sort();

        // The offsets are kept: in UTC the first one would be on Feb 29.
        assert_eq!(found, ["2024-03-01 00:30 +0200", "2024-03-03 18:00 -0500"]);
    }
}
