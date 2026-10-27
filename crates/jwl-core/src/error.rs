//! JwlError taxonomy (10.4) — typed errors for backup, manifest and database failures.
use serde::{Serialize, Serializer};
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum JwlError {
    #[error("not a zip archive")]
    NotAZip,
    #[error("missing zip entry: {0}")]
    MissingEntry(String),
    #[error("invalid manifest: {0}")]
    InvalidManifest(String),
    #[error("unsupported manifest version {found}; supported {supported}")]
    UnsupportedManifestVersion { found: i32, supported: i32 },
    #[error("unsupported schema version {found}; supported {supported}")]
    UnsupportedSchemaVersion { found: i32, supported: i32 },
    #[error("missing table: {0}")]
    MissingTable(String),
    #[error("IO error: {0}")]
    Io(String),
    #[error("sqlite error: {0}")]
    Sqlite(String),
    #[error("zip error: {0}")]
    Zip(String),
}

impl Serialize for JwlError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;
        let kind = match self {
            JwlError::NotAZip => "NotAZip",
            JwlError::MissingEntry(_) => "MissingEntry",
            JwlError::InvalidManifest(_) => "InvalidManifest",
            JwlError::UnsupportedManifestVersion { .. } => "UnsupportedManifestVersion",
            JwlError::UnsupportedSchemaVersion { .. } => "UnsupportedSchemaVersion",
            JwlError::MissingTable(_) => "MissingTable",
            JwlError::Io(_) => "Io",
            JwlError::Sqlite(_) => "Sqlite",
            JwlError::Zip(_) => "Zip",
        };
        let mut s = serializer.serialize_struct("JwlError", 2)?;
        s.serialize_field("kind", kind)?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
