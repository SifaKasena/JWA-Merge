//! Manifest, UserDataBackup — manifest file parsing and unknown-field passthrough.
use serde::{Deserialize, Serialize};
use serde_json::Map;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub name: String,
    pub creation_date: String,
    pub version: i32,
    pub r#type: i32,
    #[serde(rename = "userDataBackup")]
    pub user_data_backup: UserDataBackup,
    #[serde(flatten)]
    pub extra: Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDataBackup {
    pub database_name: String,
    pub device_name: String,
    pub hash: String,
    pub last_modified_date: String,
    pub schema_version: i32,
    #[serde(flatten)]
    pub extra: Map<String, serde_json::Value>,
}
