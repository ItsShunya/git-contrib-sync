use std::fs;
use std::path::{Path, PathBuf};

use git2::Repository;

use crate::error::warn;
use crate::{Error, Result};

/// Finds the git repos under `root`, going at most `max_depth` folders down.
/// Once it finds a repo it doesn't look inside it.
pub fn find_repos(root: &Path, max_depth: usize) -> Result<Vec<PathBuf>> {
    let mut repos = Vec::new();
    walk(root, max_depth, &mut repos)?;
    repos.sort();
    Ok(repos)
}

fn walk(dir: &Path, depth_left: usize, repos: &mut Vec<PathBuf>) -> Result<()> {
    if dir.join(".git").exists() {
        repos.push(dir.to_path_buf());
        return Ok(());
    }
    if depth_left == 0 {
        return Ok(());
    }

    let entries = fs::read_dir(dir).map_err(|source| Error::Read {
        path: dir.to_path_buf(),
        source,
    })?;
    // flatten() skips entries that can't be read. file_type() doesn't follow
    // symlinks, so a link to some other folder isn't walked into.
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            // Only the root has to be readable, other folders are skipped.
            if let Err(err) = walk(&entry.path(), depth_left - 1, repos) {
                warn(&err);
            }
        }
    }
    Ok(())
}

/// True if any remote of the repo points to one of `hosts`.
pub fn has_remote_on(repo: &Repository, hosts: &[String]) -> Result<bool, git2::Error> {
    let on_host = remote_urls(repo)?
        .iter()
        .filter_map(|url| url_host(url))
        .any(|host| hosts.iter().any(|h| h.eq_ignore_ascii_case(host)));
    Ok(on_host)
}

fn remote_urls(repo: &Repository) -> Result<Vec<String>, git2::Error> {
    let mut urls = Vec::new();
    for name in repo.remotes()?.iter() {
        if let Some(name) = name? {
            urls.push(repo.find_remote(name)?.url()?.to_string());
        }
    }
    Ok(urls)
}

/// Host of a remote URL, like `github.com` in `https://github.com/me/repo`
/// or `git@github.com:me/repo`. Local paths have no host.
fn url_host(url: &str) -> Option<&str> {
    let authority = match url.split_once("://") {
        Some((_, rest)) => rest.split('/').next()?,
        // scp-like syntax: user@host:path
        None => url.split_once(':')?.0,
    };
    // Drop the user in front and the port after.
    let host = authority.rsplit('@').next()?;
    host.split(':').next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_repos_up_to_max_depth() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for dir in [
            "a/.git",
            "group/b/.git",
            "group/b/vendor/c/.git", // inside another repo
            "x/y/too_deep/.git",
            "not_a_repo",
        ] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }

        let repos = find_repos(root, 2).unwrap();
        assert_eq!(repos, [root.join("a"), root.join("group/b")]);
    }

    // Locking a folder like this only works on Unix.
    #[cfg(unix)]
    #[test]
    fn skips_folders_it_cant_read() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("a/.git")).unwrap();
        let locked = tmp.path().join("locked");
        fs::create_dir(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

        assert_eq!(find_repos(tmp.path(), 2).unwrap(), [tmp.path().join("a")]);
    }

    #[test]
    fn missing_root_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(find_repos(&tmp.path().join("nope"), 2).is_err());
    }

    #[test]
    fn checks_every_remote() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = Repository::init(tmp.path()).unwrap();
        let hosts = ["github.com".to_string()];

        assert!(!has_remote_on(&repo, &hosts).unwrap());

        repo.remote("origin", "git@gitlab.com:me/work.git").unwrap();
        assert!(!has_remote_on(&repo, &hosts).unwrap());

        repo.remote("gh", "https://github.com/me/work.git").unwrap();
        assert!(has_remote_on(&repo, &hosts).unwrap());
    }

    #[test]
    fn host_from_url() {
        for (url, host) in [
            ("https://github.com/me/repo.git", Some("github.com")),
            ("https://me:token@gitlab.com/me/repo", Some("gitlab.com")),
            ("ssh://git@github.com:22/me/repo.git", Some("github.com")),
            ("git@github.com:me/repo.git", Some("github.com")),
            ("/srv/git/repo.git", None),
        ] {
            assert_eq!(url_host(url), host, "{url}");
        }
    }
}
