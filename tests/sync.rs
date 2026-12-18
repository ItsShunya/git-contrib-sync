use std::fs;

use git_contrib_sync::cli::{Cli, Command};
use git2::{Repository, Signature, Time};

/// Adds a commit on HEAD that adds `files`.
fn commit(repo: &Repository, email: &str, time: Time, files: &[&str]) {
    let author = Signature::new("Test", email, &time).unwrap();
    let parent = repo.head().and_then(|head| head.peel_to_commit()).ok();
    let parent_tree = parent.as_ref().map(|p| p.tree().unwrap());
    let mut tree = repo.treebuilder(parent_tree.as_ref()).unwrap();
    for file in files {
        tree.insert(file, repo.blob(b"code").unwrap(), 0o100644)
            .unwrap();
    }
    let tree = repo.find_tree(tree.write().unwrap()).unwrap();
    let parents: Vec<_> = parent.iter().collect();
    repo.commit(Some("HEAD"), &author, &author, "test", &tree, &parents)
        .unwrap();
}

/// Author times of every commit on any branch, oldest first.
fn times(repo: &Repository) -> Vec<Time> {
    let mut revwalk = repo.revwalk().unwrap();
    revwalk.push_glob("refs/heads").unwrap();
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
    commit(&work, "me@example.com", mine[0], &["main.rs"]);
    commit(&work, "me@example.com", mine[1], &["lib.rs", "flake.nix"]);
    let theirs = Time::new(1_709_424_000, 0);
    commit(&work, "someone@example.com", theirs, &["app.py"]);

    // A bare repo stands in for the one on GitHub.
    let remote_path = tmp.path().join("remote.git");
    let remote = Repository::init_bare(&remote_path).unwrap();
    let mirror_path = tmp.path().join("mirror");
    let mirror = Repository::init(&mirror_path).unwrap();
    mirror
        .remote("origin", remote_path.to_str().unwrap())
        .unwrap();

    // Paths in single quotes, so Windows backslashes aren't read as escapes.
    let config_path = tmp.path().join("config.toml");
    let text = format!(
        r#"
            author_emails = ["me@example.com"]

            [mirror]
            path = '{}'
            name = "Me"
            email = "me@example.com"
            languages = true

            [[sources]]
            kind = "local"
            root = '{}'
        "#,
        mirror_path.display(),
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

    run(Command::Sync { push: false });
    assert_eq!(times(&mirror), mine);
    assert!(times(&remote).is_empty());

    let read = |name| fs::read_to_string(mirror_path.join(name)).unwrap();
    assert_eq!(read("contrib.rs").lines().count(), 2);
    assert_eq!(read("contrib.nix").lines().count(), 1);
    assert!(!mirror_path.join("contrib.py").exists());
    assert!(mirror.statuses(None).unwrap().is_empty());

    // Nothing new, but --push still sends what wasn't pushed before.
    run(Command::Sync { push: true });
    assert_eq!(times(&mirror), mine);
    assert_eq!(times(&remote), mine);
}
