use serde::{Serialize, Serializer};

/// Errors carry plain-English messages: they're shown to the user as they are.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Couldn't read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("The scan was stopped.")]
    Cancelled,
    #[error("{0}")]
    Refused(String),
    #[error("{0} only works on Windows.")]
    Unsupported(&'static str),
    #[error("The cleanup rules file is broken: {0}")]
    Rules(String),
    #[error("Couldn't find {0}. It may have been moved or deleted.")]
    NotFound(String),
}

impl StorageError {
    pub fn io(path: impl AsRef<std::path::Path>, source: std::io::Error) -> Self {
        StorageError::Io {
            path: path.as_ref().display().to_string(),
            source,
        }
    }
}

impl Serialize for StorageError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
