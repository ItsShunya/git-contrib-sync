use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not find your config directory, use --config")]
    NoConfigDir,

    #[error("could not read {}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("invalid config in {}", path.display())]
    ParseConfig {
        path: PathBuf,
        source: toml::de::Error,
    },

    #[error("could not read git repo {}", path.display())]
    Git { path: PathBuf, source: git2::Error },

    #[error("could not write to the mirror {}", path.display())]
    WriteMirror { path: PathBuf, source: git2::Error },

    #[error("could not run git, is it installed?")]
    RunGit { source: std::io::Error },

    // git prints why on its own.
    #[error("git push failed in {}", path.display())]
    Push { path: PathBuf },
}

// Uses our Error unless told otherwise, like Result<T, git2::Error>.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Prints a problem that shouldn't stop the run, with its cause.
pub fn warn(err: &Error) {
    match std::error::Error::source(err) {
        Some(cause) => eprintln!("warning: {err}: {cause}"),
        None => eprintln!("warning: {err}"),
    }
}
