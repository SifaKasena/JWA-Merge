//! Load / inspect / write / orchestrate backup files — BackupFileService equivalent.
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::JwlError;
use crate::report::BackupSummary;

/// Inspect a .jwlibrary at path, writing extracted SQLite into work_dir,
/// then return summary. Work_dir must exist; caller supplies it.
pub fn inspect_backup(path: &Path, work_dir: &Path) -> Result<BackupSummary, JwlError> {
    let mut archive =
        zip::ZipArchive::new(File::open(path).map_err(|e| JwlError::Io(format!("{}", e)))?)
            .map_err(|_| JwlError::NotAZip)?;

    // 1. Find manifest.json case-insensitively
    let manifest_name = find_entry_case_insensitive(&mut archive, "manifest.json")
        .ok_or_else(|| JwlError::MissingEntry("manifest.json".into()))?;

    let mut mf = archive
        .by_name(&manifest_name)
        .map_err(|_| JwlError::MissingEntry("manifest.json".into()))?;
    let mut manifest_str = String::new();
    mf.read_to_string(&mut manifest_str)
        .map_err(|e| JwlError::Io(format!("{}", e)))?;
    drop(mf); // end borrow

    let manifest: crate::manifest::Manifest = serde_json::from_str(&manifest_str)
        .map_err(|e| JwlError::InvalidManifest(format!("{}", e)))?;

    // Version checks first (plan: before other validation)
    if manifest.version != 1 {
        return Err(JwlError::UnsupportedManifestVersion {
            found: manifest.version,
            supported: 1,
        });
    }
    if manifest.user_data_backup.schema_version != 16 {
        return Err(JwlError::UnsupportedSchemaVersion {
            found: manifest.user_data_backup.schema_version,
            supported: 16,
        });
    }

    // Required fields non-empty
    if manifest.name.trim().is_empty() {
        return Err(JwlError::InvalidManifest("name is empty".into()));
    }
    if manifest.creation_date.trim().is_empty() {
        return Err(JwlError::InvalidManifest("creationDate is empty".into()));
    }
    let udb = &manifest.user_data_backup;
    if udb.database_name.trim().is_empty() {
        return Err(JwlError::InvalidManifest(
            "userDataBackup.databaseName is empty".into(),
        ));
    }
    if udb.device_name.trim().is_empty() {
        return Err(JwlError::InvalidManifest(
            "userDataBackup.deviceName is empty".into(),
        ));
    }
    if udb.hash.trim().is_empty() {
        return Err(JwlError::InvalidManifest(
            "userDataBackup.hash is empty".into(),
        ));
    }
    if udb.last_modified_date.trim().is_empty() {
        return Err(JwlError::InvalidManifest(
            "userDataBackup.lastModifiedDate is empty".into(),
        ));
    }

    // 2. Find DB entry by name from manifest (case-insensitive match of entry file name)
    let db_name_in_manifest = udb.database_name.as_str();
    // Try direct match first (case-sensitive path), then case-insensitive on last component
    let db_entry = find_entry_case_insensitive(&mut archive, db_name_in_manifest)
        .or_else(|| find_entry_case_insensitive_by_basename(&mut archive, db_name_in_manifest))
        .ok_or_else(|| JwlError::MissingEntry(db_name_in_manifest.to_string()))?;

    // 4. Extract DB to temp file inside work_dir
    std::fs::create_dir_all(work_dir).map_err(|e| JwlError::Io(format!("{}", e)))?;
    let temp_db =
        tempfile::NamedTempFile::new_in(work_dir).map_err(|e| JwlError::Io(format!("{}", e)))?;
    let temp_path = temp_db.into_temp_path();
    {
        let mut db_file = archive
            .by_name(&db_entry)
            .map_err(|_| JwlError::MissingEntry(db_entry.clone()))?;
        let mut out_file = File::create(&temp_path).map_err(|e| JwlError::Io(format!("{}", e)))?;
        std::io::copy(&mut db_file, &mut out_file).map_err(|e| JwlError::Io(format!("{}", e)))?;
    }

    // 4. Open SQLite read-only for counts
    let conn = rusqlite::Connection::open_with_flags(
        &temp_path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| JwlError::Sqlite(format!("{}", e)))?;

    let counts = crate::db_io::count_tables(&conn)?;
    let has_media = counts.get("IndependentMedia").copied().unwrap_or(0) > 0;

    // 5. Clean up temp DB on all exit paths (drop of NamedTempFile after closing)
    // But NamedTempFile already deletes when dropped; we must keep it long enough.
    // Since we need to read, we keep it open until end, then let drop delete.
    // To be safe on error, wrap in a helper that deletes explicitly.
    let summary = BackupSummary {
        file_name: path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        device_name: manifest.user_data_backup.device_name.clone(),
        creation_date: manifest.creation_date.clone(),
        schema_version: manifest.user_data_backup.schema_version,
        has_media,
        counts,
    };

    // Explicit removal; NamedTempFile also tries on drop (no-op if already gone)
    let _ = std::fs::remove_file(&temp_path);
    Ok(summary)
}

fn find_entry_case_insensitive(archive: &mut zip::ZipArchive<File>, want: &str) -> Option<String> {
    for i in 0..archive.len() {
        if let Ok(f) = archive.by_index(i) {
            if let Some(name) = f.enclosed_name() {
                if name
                    .as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(want)
                {
                    return Some(name.to_string_lossy().into_owned());
                }
            }
        }
    }
    None
}

fn find_entry_case_insensitive_by_basename(
    archive: &mut zip::ZipArchive<File>,
    want: &str,
) -> Option<String> {
    for i in 0..archive.len() {
        if let Ok(f) = archive.by_index(i) {
            if let Some(name) = f.enclosed_name() {
                if let Some(base) = name.file_name() {
                    if base.to_string_lossy().eq_ignore_ascii_case(want) {
                        return Some(name.to_string_lossy().into_owned());
                    }
                }
            }
        }
    }
    None
}
