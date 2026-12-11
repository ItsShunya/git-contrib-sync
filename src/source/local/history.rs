use git2::Repository;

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

        if mine && let Some(contribution) = Contribution::from_git_time(author.when()) {
            commits.push(contribution);
        }
    }
    Ok(commits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{FORMAT, commit};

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
