pub mod backup;
pub mod clean;
pub mod database;
pub mod db_io;
pub mod error;
pub mod manifest;

#[cfg(test)]
mod manifest_tests;
#[cfg(test)]
mod backup_tests;
pub mod merge;
pub mod model;
pub mod report;
pub use report::BackupSummary;
pub use error::JwlError;

pub fn inspect_backup(path: &std::path::Path, work_dir: &std::path::Path) -> Result<BackupSummary, JwlError> {
    crate::backup::inspect_backup(path, work_dir)
}
pub mod validity;

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }
}
