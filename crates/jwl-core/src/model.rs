//! Row structs per table (Appendix A + Step 1 facts).
use rusqlite::{Row, types::Value};

/// Single source of truth for column names; used by reader, writer, guard.
pub trait TableRow: Sized + Clone + PartialEq + std::fmt::Debug {
    const TABLE: &'static str;
    const COLUMNS: &'static [&'static str];
    fn from_row(row: &Row) -> rusqlite::Result<Self>;
    fn to_values(&self) -> Vec<Value>;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub location_id: i64,
    pub book_number: Option<i64>,
    pub chapter_number: Option<i64>,
    pub document_id: Option<i64>,
    pub track: Option<i64>,
    pub issue_tag_number: i64,
    pub key_symbol: String,
    pub meps_language: Option<i64>,
    pub r#type: i64,
    pub title: Option<String>,
    pub specialty: Option<String>,
    pub edition: Option<String>,
}

impl TableRow for Location {
    const TABLE: &'static str = "Location";
    const COLUMNS: &'static [&'static str] = &[
        "LocationId", "BookNumber", "ChapterNumber", "DocumentId", "Track",
        "IssueTagNumber", "KeySymbol", "MepsLanguage", "Type", "Title",
        "Specialty", "Edition",
    ];

    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Location {
            location_id: row.get(0)?,
            book_number: row.get(1)?,
            chapter_number: row.get(2)?,
            document_id: row.get(3)?,
            track: row.get(4)?,
            issue_tag_number: row.get(5)?,
            key_symbol: row.get(6)?,
            meps_language: row.get(7)?,
            r#type: row.get(8)?,
            title: row.get(9)?,
            specialty: row.get(10)?,
            edition: row.get(11)?,
        })
    }

    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.location_id),
            self.book_number.map(Value::Integer).unwrap_or(Value::Null),
            self.chapter_number.map(Value::Integer).unwrap_or(Value::Null),
            self.document_id.map(Value::Integer).unwrap_or(Value::Null),
            self.track.map(Value::Integer).unwrap_or(Value::Null),
            Value::Integer(self.issue_tag_number),
            Value::Text(self.key_symbol.clone()),
            self.meps_language.map(Value::Integer).unwrap_or(Value::Null),
            Value::Integer(self.r#type),
            self.title.as_ref().map(|s| Value::Text(s.clone())).unwrap_or(Value::Null),
            self.specialty.as_ref().map(|s| Value::Text(s.clone())).unwrap_or(Value::Null),
            self.edition.as_ref().map(|s| Value::Text(s.clone())).unwrap_or(Value::Null),
        ]
    }
}
