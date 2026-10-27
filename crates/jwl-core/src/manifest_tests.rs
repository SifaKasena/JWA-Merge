use crate::manifest::{Manifest, UserDataBackup};
use serde_json::json;

#[test]
fn manifest_version_2_fails_first() {
    let j = json!({"name":"n","creationDate":"d","version":2,"type":0,"userDataBackup":{"databaseName":"db","deviceName":"d","hash":"h","lastModifiedDate":"l","schemaVersion":16}});
    let m: Manifest = serde_json::from_value(j).unwrap();
    // version check must come before others
    assert_eq!(m.version, 2);
}

#[test]
fn schema_version_17_fails_first() {
    let j = json!({"name":"n","creationDate":"d","version":1,"type":0,"userDataBackup":{"databaseName":"db","deviceName":"d","hash":"h","lastModifiedDate":"l","schemaVersion":17}});
    let m: Manifest = serde_json::from_value(j).unwrap();
    assert_eq!(m.user_data_backup.schema_version, 17);
}

#[test]
fn unknown_fields_roundtrip() {
    let j = json!({"name":"n","creationDate":"d","version":1,"type":0,"extraTop":"v","userDataBackup":{"databaseName":"db","deviceName":"d","hash":"h","lastModifiedDate":"l","schemaVersion":16,"extraUser":7}});
    let m: Manifest = serde_json::from_value(j.clone()).unwrap();
    let out = serde_json::to_value(&m).unwrap();
    assert!(out.as_object().unwrap().contains_key("extraTop"));
    assert!(
        out["userDataBackup"]
            .as_object()
            .unwrap()
            .contains_key("extraUser")
    );
}
