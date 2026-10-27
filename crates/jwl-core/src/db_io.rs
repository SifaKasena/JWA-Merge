//! Table count queries — fixed 15 data tables, never SQL from input.
use crate::error::JwlError;
use rusqlite::Connection;
use std::collections::BTreeMap;

pub const DATA_TABLES: &[&str] = &[
    "Location",
    "Note",
    "Tag",
    "TagMap",
    "BlockRange",
    "Bookmark",
    "UserMark",
    "InputField",
    "IndependentMedia",
    "PlaylistItem",
    "PlaylistItemIndependentMediaMap",
    "PlaylistItemLocationMap",
    "PlaylistItemMarker",
    "PlaylistItemMarkerBibleVerseMap",
    "PlaylistItemMarkerParagraphMap",
];

pub fn count_tables(conn: &Connection) -> Result<BTreeMap<String, u64>, JwlError> {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for tbl in DATA_TABLES {
        // Verify table exists first; missing = error
        let exists: i64 = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
                [*tbl],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if exists == 0 {
            return Err(JwlError::MissingTable(tbl.to_string()));
        }
        let n: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {}", tbl), [], |row| {
                row.get(0)
            })
            .map_err(|e| JwlError::Sqlite(format!("count {}: {}", tbl, e)))?;
        counts.insert(tbl.to_string(), n as u64);
    }
    Ok(counts)
}
