use serde::{Serialize, Serializer};

/// Every error is a plain sentence the UI can show as is.
#[derive(Debug, thiserror::Error)]
pub enum HubError {
    #[error("{0}")]
    Message(String),
    #[error("{what}: {source}")]
    Io { what: String, source: std::io::Error },
    #[error("This only works on Windows.")]
    WindowsOnly,
}

impl HubError {
    pub fn msg(text: impl Into<String>) -> Self {
        HubError::Message(text.into())
    }
    pub fn io(what: impl Into<String>, source: std::io::Error) -> Self {
        HubError::Io { what: what.into(), source }
    }
}

impl Serialize for HubError {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, HubError>;
