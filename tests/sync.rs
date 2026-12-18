use std::fs;

use git_contrib_sync::cli::{Cli, Command};
use git2::{Repository, Signature, Time};

/// Adds an empty commit on HEAD.
fn commit(repo: &Repository, email: &str, time: Time) {
    let author = Signature::new("Test", email, &time).unwrap();
    let tree_id = repo.treebuilder(None).unwrap().write().unwrap();
    let tree = repo.find_tree(tree_id).unwrap();
    let parent = repo.head().and_then(|head| head.peel_to_commit()).ok();
    let parents: Vec<_> = parent.iter().collect();
    repo.commit(Some("HEAD"), &author, &author, "test", &tree, &parents)
        .unwrap();
}

/// Author times of every commit on HEAD, oldest first.
fn times(repo: &Repository) -> Vec<Time> {
    let mut revwalk = repo.revwalk().unwrap();
    revwalk.push_head().unwrap();
    let mut times: Vec<Time> = revwalk
        .map(|oid| repo.find_commit(oid.unwrap()).unwrap().author().when())
        .collect();
    times.sort();
    times
}

#[test]
fn syncs_my_commits_once() {
    let tmp = tempfile::tempdir().unwrap();

    let work = Repository::init(tmp.path().join("repos/work")).unwrap();
    let mine = [Time::new(1_709_251_200, 60), Time::new(1_709_337_600, -300)];
    for time in mine {
        commit(&work, "me@example.com", time);
    }
    commit(&work, "someone@example.com", Time::new(1_709_424_000, 0));

    let mirror = Repository::init(tmp.path().join("mirror")).unwrap();
    let mut config = mirror.config().unwrap();
    config.set_str("user.name", "Me").unwrap();
    config.set_str("user.email", "me@example.com").unwrap();

    let config_path = tmp.path().join("config.toml");
    let text = format!(
        r#"
            mirror = "{}"
            author_emails = ["me@example.com"]

            [[sources]]
            kind = "local"
            root = "{}"
        "#,
        tmp.path().join("mirror").display(),
        tmp.path().join("repos").display(),
    );
    fs::write(&config_path, text).unwrap();

    let run = |command| {
        let cli = Cli {
            config: Some(config_path.clone()),
            command,
        };
        git_contrib_sync::run(cli).unwrap();
    };

    run(Command::Plan);
    assert!(mirror.is_empty().unwrap());

    run(Command::Sync);
    assert_eq!(times(&mirror), mine);

    // Already in the mirror, so nothing new.
    run(Command::Sync);
    assert_eq!(times(&mirror), mine);
}
