use std::fs::File;
use std::io::{Write, Cursor};
use std::path::{Path, PathBuf};
use zip::write::FileOptions;
use zip::ZipWriter;
use rusqlite::{Connection, params};

/// Build a synthetic .jwlibrary in `dir` with the given modifications.
pub fn build_backup(
    dir: &Path,
    name: &str,
    opts: &FixtureOptions,
) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let out = dir.join(format!("{}.jwlibrary", name));

    // Manifest
    let mut manifest = serde_json::json!({
        "name": opts.manifest_name.as_deref().unwrap_or("Fixture"),
        "creationDate": opts.creation_date.as_deref().unwrap_or("2024-01-01T00:00:00Z"),
        "version": opts.manifest_version.unwrap_or(1),
        "type": 0,
        "userDataBackup": {
            "databaseName": opts.db_name.as_deref().unwrap_or("userData.db"),
            "deviceName": opts.device_name.as_deref().unwrap_or("Device"),
            "hash": "a".repeat(64),
            "lastModifiedDate": "2024-01-01T00:00:00Z",
            "schemaVersion": opts.schema_version.unwrap_or(16)
        }
    });
    if opts.extra_fields {
        manifest.as_object_mut().unwrap().insert("extraTop".into(), serde_json::json!("val"));
        manifest["userDataBackup"].as_object_mut().unwrap().insert("extraUser".into(), serde_json::json!(42));
    }
    if opts.missing_manifest {
        // Don't write manifest
    } else if opts.empty_field == Some("name") {
        manifest["name"] = serde_json::Value::String("".into());
    } else if opts.empty_field == Some("deviceName") {
        manifest["userDataBackup"]["deviceName"] = serde_json::Value::String("".into());
    }

    // SQLite DB
    let db_path = dir.join("userData.db");
    let conn = Connection::open(&db_path).unwrap();
    conn.execute("CREATE TABLE IF NOT EXISTS LastModified (LastModified TEXT)", []).unwrap();
    conn.execute("INSERT OR IGNORE INTO LastModified VALUES ('2024-01-01T00:00:00Z')", []).unwrap();

    for tbl in DATA_TABLES {
        conn.execute(&format!("CREATE TABLE IF NOT EXISTS {} (id INTEGER PRIMARY KEY)", tbl), []).unwrap();
        if !opts.dropped_table.as_ref().map_or(false, |d| d == *tbl) && opts.row_counts.get(*tbl).copied().unwrap_or(0) > 0 {
            let n = opts.row_counts.get(*tbl).copied().unwrap_or(0);
            for i in 0..n {
                conn.execute(&format!("INSERT INTO {} (id) VALUES (?)", tbl), params![i + 1]).unwrap();
            }
        }
    }
    // IndependentMedia for hasMedia
    if opts.has_media {
        conn.execute("CREATE TABLE IF NOT EXISTS IndependentMedia (IndependentMediaId INTEGER PRIMARY KEY, FilePath TEXT)", []).unwrap();
        conn.execute("INSERT INTO IndependentMedia VALUES (1, 'a.png')", []).unwrap();
    }
    conn.execute("CREATE TABLE IF NOT EXISTS IndependentMedia (IndependentMediaId INTEGER PRIMARY KEY, FilePath TEXT)", []).unwrap();
    drop(conn);

    // Write zip
    let file = File::create(&out).unwrap();
    let mut zip = ZipWriter::new(file);
    let opts = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    if !opts.missing_manifest {
        zip.start_file("manifest.json", opts).unwrap();
        zip.write_all(manifest.to_string().as_bytes()).unwrap();
    }

    // DB entry name: case-insensitive lookup expected; keep as manifest says
    let db_entry_name = opts.db_name.as_deref().unwrap_or("userData.db");
    zip.start_file(db_entry_name, opts).unwrap();
    let db_bytes = std::fs::read(&db_path).unwrap();
    zip.write_all(&db_bytes).unwrap();

    // Media entry only if has_media and we want it in zip
    if opts.has_media {
        zip.start_file("media/a.png", opts).unwrap();
        zip.write_all(b"fake").unwrap();
    }

    zip.finish().unwrap();
    std::fs::remove_file(&db_path).unwrap();
    out
}

pub const DATA_TABLES: &[&str] = &[
    "Location", "Note", "Tag", "TagMap", "BlockRange", "Bookmark",
    "UserMark", "InputField", "IndependentMedia", "PlaylistItem",
    "PlaylistItemIndependentMediaMap", "PlaylistItemLocationMap",
    "PlaylistItemMarker", "PlaylistItemMarkerBibleVerseMap", "PlaylistItemMarkerParagraphMap",
];

pub struct FixtureOptions<'a> {
    pub manifest_name: Option<&'a str>,
    pub creation_date: Option<&'a str>,
    pub manifest_version: Option<i32>,
    pub schema_version: Option<i32>,
    pub db_name: Option<&'a str>,
    pub device_name: Option<&'a str>,
    pub extra_fields: bool,
    pub missing_manifest: bool,
    pub empty_field: Option<&'a str>, // "name" or "deviceName"
    pub dropped_table: Option<&'a str>,
    pub row_counts: std::collections::BTreeMap<&'a str, u64>,
    pub has_media: bool,
}

impl Default for FixtureOptions<'_> {
    fn default() -> Self {
        Self {
            manifest_name: None,
            creation_date: None,
            manifest_version: None,
            schema_version: None,
            db_name: None,
            device_name: None,
            extra_fields: false,
            missing_manifest: false,
            empty_field: None,
            dropped_table: None,
            row_counts: std::collections::BTreeMap::new(),
            has_media: false,
        }
    }
}
