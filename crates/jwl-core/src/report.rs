//! MergeReport, counts, warnings — progress reporting and result summary.
use serde::{Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    /// Display file name (added by app shell; here just the basename of path)
    pub file_name: String,
    pub device_name: String,
    pub creation_date: String,
    pub schema_version: i32,
    pub has_media: bool,
    pub counts: BTreeMap<String, u64>,
}
