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
}

// Uses our Error unless told otherwise, like Result<T, git2::Error>.
pub type Result<T, E = Error> = std::result::Result<T, E>;
