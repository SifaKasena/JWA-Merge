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

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub note_id: i64,
    pub guid: String,
    pub user_mark_id: Option<i64>,
    pub location_id: Option<i64>,
    pub title: Option<String>,
    pub content: Option<String>,
    pub last_modified: String,
    pub block_type: i64,
    pub block_identifier: Option<i64>,
}

impl TableRow for Note {
    const TABLE: &'static str = "Note";
    const COLUMNS: &'static [&'static str] = &[
        "NoteId", "Guid", "UserMarkId", "LocationId", "Title",
        "Content", "LastModified", "BlockType", "BlockIdentifier",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Note {
            note_id: row.get(0)?, guid: row.get(1)?, user_mark_id: row.get(2)?,
            location_id: row.get(3)?, title: row.get(4)?, content: row.get(5)?,
            last_modified: row.get(6)?, block_type: row.get(7)?, block_identifier: row.get(8)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.note_id), Value::Text(self.guid.clone()),
            self.user_mark_id.map(Value::Integer).unwrap_or(Value::Null),
            self.location_id.map(Value::Integer).unwrap_or(Value::Null),
            self.title.as_ref().map(|s| Value::Text(s.clone())).unwrap_or(Value::Null),
            self.content.as_ref().map(|s| Value::Text(s.clone())).unwrap_or(Value::Null),
            Value::Text(self.last_modified.clone()), Value::Integer(self.block_type),
            self.block_identifier.map(Value::Integer).unwrap_or(Value::Null),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub tag_id: i64,
    pub r#type: i64,
    pub name: String,
}

impl TableRow for Tag {
    const TABLE: &'static str = "Tag";
    const COLUMNS: &'static [&'static str] = &["TagId", "Type", "Name"];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Tag { tag_id: row.get(0)?, r#type: row.get(1)?, name: row.get(2)? })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![Value::Integer(self.tag_id), Value::Integer(self.r#type), Value::Text(self.name.clone())]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UserMark {
    pub user_mark_id: i64,
    pub color_index: i64,
    pub location_id: i64,
    pub style_index: i64,
    pub user_mark_guid: String,
    pub version: i64,
}

impl TableRow for UserMark {
    const TABLE: &'static str = "UserMark";
    const COLUMNS: &'static [&'static str] = &[
        "UserMarkId", "ColorIndex", "LocationId", "StyleIndex", "UserMarkGuid", "Version",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(UserMark {
            user_mark_id: row.get(0)?, color_index: row.get(1)?, location_id: row.get(2)?,
            style_index: row.get(3)?, user_mark_guid: row.get(4)?, version: row.get(5)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.user_mark_id), Value::Integer(self.color_index),
            Value::Integer(self.location_id), Value::Integer(self.style_index),
            Value::Text(self.user_mark_guid.clone()), Value::Integer(self.version),
        ]
    }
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
