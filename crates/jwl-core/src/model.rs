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
        "NoteId",
        "Guid",
        "UserMarkId",
        "LocationId",
        "Title",
        "Content",
        "LastModified",
        "BlockType",
        "BlockIdentifier",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Note {
            note_id: row.get(0)?,
            guid: row.get(1)?,
            user_mark_id: row.get(2)?,
            location_id: row.get(3)?,
            title: row.get(4)?,
            content: row.get(5)?,
            last_modified: row.get(6)?,
            block_type: row.get(7)?,
            block_identifier: row.get(8)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.note_id),
            Value::Text(self.guid.clone()),
            self.user_mark_id.map(Value::Integer).unwrap_or(Value::Null),
            self.location_id.map(Value::Integer).unwrap_or(Value::Null),
            self.title
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
            self.content
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
            Value::Text(self.last_modified.clone()),
            Value::Integer(self.block_type),
            self.block_identifier
                .map(Value::Integer)
                .unwrap_or(Value::Null),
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
        Ok(Tag {
            tag_id: row.get(0)?,
            r#type: row.get(1)?,
            name: row.get(2)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.tag_id),
            Value::Integer(self.r#type),
            Value::Text(self.name.clone()),
        ]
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
        "UserMarkId",
        "ColorIndex",
        "LocationId",
        "StyleIndex",
        "UserMarkGuid",
        "Version",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(UserMark {
            user_mark_id: row.get(0)?,
            color_index: row.get(1)?,
            location_id: row.get(2)?,
            style_index: row.get(3)?,
            user_mark_guid: row.get(4)?,
            version: row.get(5)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.user_mark_id),
            Value::Integer(self.color_index),
            Value::Integer(self.location_id),
            Value::Integer(self.style_index),
            Value::Text(self.user_mark_guid.clone()),
            Value::Integer(self.version),
        ]
    }
}

impl TableRow for Location {
    const TABLE: &'static str = "Location";
    const COLUMNS: &'static [&'static str] = &[
        "LocationId",
        "BookNumber",
        "ChapterNumber",
        "DocumentId",
        "Track",
        "IssueTagNumber",
        "KeySymbol",
        "MepsLanguage",
        "Type",
        "Title",
        "Specialty",
        "Edition",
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
            self.chapter_number
                .map(Value::Integer)
                .unwrap_or(Value::Null),
            self.document_id.map(Value::Integer).unwrap_or(Value::Null),
            self.track.map(Value::Integer).unwrap_or(Value::Null),
            Value::Integer(self.issue_tag_number),
            Value::Text(self.key_symbol.clone()),
            self.meps_language
                .map(Value::Integer)
                .unwrap_or(Value::Null),
            Value::Integer(self.r#type),
            self.title
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
            self.specialty
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
            self.edition
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockRange {
    pub block_range_id: i64,
    pub block_type: i64,
    pub identifier: i64,
    pub start_token: Option<i64>,
    pub end_token: Option<i64>,
    pub user_mark_id: i64,
}
impl TableRow for BlockRange {
    const TABLE: &'static str = "BlockRange";
    const COLUMNS: &'static [&'static str] = &[
        "BlockRangeId",
        "BlockType",
        "Identifier",
        "StartToken",
        "EndToken",
        "UserMarkId",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(BlockRange {
            block_range_id: row.get(0)?,
            block_type: row.get(1)?,
            identifier: row.get(2)?,
            start_token: row.get(3)?,
            end_token: row.get(4)?,
            user_mark_id: row.get(5)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.block_range_id),
            Value::Integer(self.block_type),
            Value::Integer(self.identifier),
            self.start_token.map(Value::Integer).unwrap_or(Value::Null),
            self.end_token.map(Value::Integer).unwrap_or(Value::Null),
            Value::Integer(self.user_mark_id),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub bookmark_id: i64,
    pub location_id: i64,
    pub publication_location_id: i64,
    pub slot: i64,
    pub title: String,
    pub snippet: Option<String>,
    pub block_type: i64,
    pub block_identifier: Option<i64>,
}
impl TableRow for Bookmark {
    const TABLE: &'static str = "Bookmark";
    const COLUMNS: &'static [&'static str] = &[
        "BookmarkId",
        "LocationId",
        "PublicationLocationId",
        "Slot",
        "Title",
        "Snippet",
        "BlockType",
        "BlockIdentifier",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Bookmark {
            bookmark_id: row.get(0)?,
            location_id: row.get(1)?,
            publication_location_id: row.get(2)?,
            slot: row.get(3)?,
            title: row.get(4)?,
            snippet: row.get(5)?,
            block_type: row.get(6)?,
            block_identifier: row.get(7)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.bookmark_id),
            Value::Integer(self.location_id),
            Value::Integer(self.publication_location_id),
            Value::Integer(self.slot),
            Value::Text(self.title.clone()),
            self.snippet
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
            Value::Integer(self.block_type),
            self.block_identifier
                .map(Value::Integer)
                .unwrap_or(Value::Null),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndependentMedia {
    pub independent_media_id: i64,
    pub original_file_name: String,
    pub file_path: String,
    pub mime_type: String,
    pub hash: String,
}
impl TableRow for IndependentMedia {
    const TABLE: &'static str = "IndependentMedia";
    const COLUMNS: &'static [&'static str] = &[
        "IndependentMediaId",
        "OriginalFileName",
        "FilePath",
        "MimeType",
        "Hash",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(IndependentMedia {
            independent_media_id: row.get(0)?,
            original_file_name: row.get(1)?,
            file_path: row.get(2)?,
            mime_type: row.get(3)?,
            hash: row.get(4)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.independent_media_id),
            Value::Text(self.original_file_name.clone()),
            Value::Text(self.file_path.clone()),
            Value::Text(self.mime_type.clone()),
            Value::Text(self.hash.clone()),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputField {
    pub location_id: i64,
    pub text_tag: String,
    pub value: String,
}
impl TableRow for InputField {
    const TABLE: &'static str = "InputField";
    const COLUMNS: &'static [&'static str] = &["LocationId", "TextTag", "Value"];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(InputField {
            location_id: row.get(0)?,
            text_tag: row.get(1)?,
            value: row.get(2)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.location_id),
            Value::Text(self.text_tag.clone()),
            Value::Text(self.value.clone()),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TagMap {
    pub tag_map_id: i64,
    pub playlist_item_id: Option<i64>,
    pub location_id: Option<i64>,
    pub note_id: Option<i64>,
    pub tag_id: i64,
    pub position: i64,
}
impl TableRow for TagMap {
    const TABLE: &'static str = "TagMap";
    const COLUMNS: &'static [&'static str] = &[
        "TagMapId",
        "PlaylistItemId",
        "LocationId",
        "NoteId",
        "TagId",
        "Position",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(TagMap {
            tag_map_id: row.get(0)?,
            playlist_item_id: row.get(1)?,
            location_id: row.get(2)?,
            note_id: row.get(3)?,
            tag_id: row.get(4)?,
            position: row.get(5)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.tag_map_id),
            self.playlist_item_id
                .map(Value::Integer)
                .unwrap_or(Value::Null),
            self.location_id.map(Value::Integer).unwrap_or(Value::Null),
            self.note_id.map(Value::Integer).unwrap_or(Value::Null),
            Value::Integer(self.tag_id),
            Value::Integer(self.position),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LastModified {
    pub last_modified: String,
}
impl TableRow for LastModified {
    const TABLE: &'static str = "LastModified";
    const COLUMNS: &'static [&'static str] = &["LastModified"];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(LastModified {
            last_modified: row.get(0)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![Value::Text(self.last_modified.clone())]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItem {
    pub playlist_item_id: i64,
    pub label: String,
    pub start_trim_offset_ticks: Option<i64>,
    pub end_trim_offset_ticks: Option<i64>,
    pub accuracy: i64,
    pub end_action: i64,
    pub thumbnail_file_path: Option<String>,
}
impl TableRow for PlaylistItem {
    const TABLE: &'static str = "PlaylistItem";
    const COLUMNS: &'static [&'static str] = &[
        "PlaylistItemId",
        "Label",
        "StartTrimOffsetTicks",
        "EndTrimOffsetTicks",
        "Accuracy",
        "EndAction",
        "ThumbnailFilePath",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItem {
            playlist_item_id: row.get(0)?,
            label: row.get(1)?,
            start_trim_offset_ticks: row.get(2)?,
            end_trim_offset_ticks: row.get(3)?,
            accuracy: row.get(4)?,
            end_action: row.get(5)?,
            thumbnail_file_path: row.get(6)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_id),
            Value::Text(self.label.clone()),
            self.start_trim_offset_ticks
                .map(Value::Integer)
                .unwrap_or(Value::Null),
            self.end_trim_offset_ticks
                .map(Value::Integer)
                .unwrap_or(Value::Null),
            Value::Integer(self.accuracy),
            Value::Integer(self.end_action),
            self.thumbnail_file_path
                .as_ref()
                .map(|s| Value::Text(s.clone()))
                .unwrap_or(Value::Null),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItemIndependentMediaMap {
    pub playlist_item_id: i64,
    pub independent_media_id: i64,
    pub duration_ticks: i64,
}
impl TableRow for PlaylistItemIndependentMediaMap {
    const TABLE: &'static str = "PlaylistItemIndependentMediaMap";
    const COLUMNS: &'static [&'static str] =
        &["PlaylistItemId", "IndependentMediaId", "DurationTicks"];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItemIndependentMediaMap {
            playlist_item_id: row.get(0)?,
            independent_media_id: row.get(1)?,
            duration_ticks: row.get(2)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_id),
            Value::Integer(self.independent_media_id),
            Value::Integer(self.duration_ticks),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItemLocationMap {
    pub playlist_item_id: i64,
    pub location_id: i64,
    pub major_multimedia_type: i64,
    pub base_duration_ticks: Option<i64>,
}
impl TableRow for PlaylistItemLocationMap {
    const TABLE: &'static str = "PlaylistItemLocationMap";
    const COLUMNS: &'static [&'static str] = &[
        "PlaylistItemId",
        "LocationId",
        "MajorMultimediaType",
        "BaseDurationTicks",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItemLocationMap {
            playlist_item_id: row.get(0)?,
            location_id: row.get(1)?,
            major_multimedia_type: row.get(2)?,
            base_duration_ticks: row.get(3)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_id),
            Value::Integer(self.location_id),
            Value::Integer(self.major_multimedia_type),
            self.base_duration_ticks
                .map(Value::Integer)
                .unwrap_or(Value::Null),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItemMarker {
    pub playlist_item_marker_id: i64,
    pub playlist_item_id: i64,
    pub label: String,
    pub start_time_ticks: i64,
    pub duration_ticks: i64,
    pub end_transition_duration_ticks: i64,
}
impl TableRow for PlaylistItemMarker {
    const TABLE: &'static str = "PlaylistItemMarker";
    const COLUMNS: &'static [&'static str] = &[
        "PlaylistItemMarkerId",
        "PlaylistItemId",
        "Label",
        "StartTimeTicks",
        "DurationTicks",
        "EndTransitionDurationTicks",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItemMarker {
            playlist_item_marker_id: row.get(0)?,
            playlist_item_id: row.get(1)?,
            label: row.get(2)?,
            start_time_ticks: row.get(3)?,
            duration_ticks: row.get(4)?,
            end_transition_duration_ticks: row.get(5)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_marker_id),
            Value::Integer(self.playlist_item_id),
            Value::Text(self.label.clone()),
            Value::Integer(self.start_time_ticks),
            Value::Integer(self.duration_ticks),
            Value::Integer(self.end_transition_duration_ticks),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItemMarkerBibleVerseMap {
    pub playlist_item_marker_id: i64,
    pub verse_id: i64,
}
impl TableRow for PlaylistItemMarkerBibleVerseMap {
    const TABLE: &'static str = "PlaylistItemMarkerBibleVerseMap";
    const COLUMNS: &'static [&'static str] = &["PlaylistItemMarkerId", "VerseId"];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItemMarkerBibleVerseMap {
            playlist_item_marker_id: row.get(0)?,
            verse_id: row.get(1)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_marker_id),
            Value::Integer(self.verse_id),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItemMarkerParagraphMap {
    pub playlist_item_marker_id: i64,
    pub meps_document_id: i64,
    pub paragraph_index: i64,
    pub marker_index_within_paragraph: i64,
}
impl TableRow for PlaylistItemMarkerParagraphMap {
    const TABLE: &'static str = "PlaylistItemMarkerParagraphMap";
    const COLUMNS: &'static [&'static str] = &[
        "PlaylistItemMarkerId",
        "MepsDocumentId",
        "ParagraphIndex",
        "MarkerIndexWithinParagraph",
    ];
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(PlaylistItemMarkerParagraphMap {
            playlist_item_marker_id: row.get(0)?,
            meps_document_id: row.get(1)?,
            paragraph_index: row.get(2)?,
            marker_index_within_paragraph: row.get(3)?,
        })
    }
    fn to_values(&self) -> Vec<Value> {
        vec![
            Value::Integer(self.playlist_item_marker_id),
            Value::Integer(self.meps_document_id),
            Value::Integer(self.paragraph_index),
            Value::Integer(self.marker_index_within_paragraph),
        ]
    }
}
pub const READ_ORDER: &[&str] = &[
    "BlockRange",
    "Bookmark",
    "IndependentMedia",
    "InputField",
    "Location",
    "Note",
    "PlaylistItem",
    "PlaylistItemIndependentMediaMap",
    "PlaylistItemLocationMap",
    "PlaylistItemMarker",
    "PlaylistItemMarkerBibleVerseMap",
    "PlaylistItemMarkerParagraphMap",
    "Tag",
    "TagMap",
    "UserMark",
];
pub const WRITE_ORDER: &[&str] = &[
    "Location",
    "UserMark",
    "Tag",
    "Note",
    "IndependentMedia",
    "PlaylistItem",
    "PlaylistItemIndependentMediaMap",
    "PlaylistItemLocationMap",
    "PlaylistItemMarker",
    "PlaylistItemMarkerBibleVerseMap",
    "PlaylistItemMarkerParagraphMap",
    "TagMap",
    "InputField",
    "Bookmark",
    "BlockRange",
];

#[cfg(test)]
mod order_tests {
    use super::{READ_ORDER, WRITE_ORDER};
    #[test]
    fn both_have_15_no_dups() {
        assert_eq!(READ_ORDER.len(), 15);
        assert_eq!(WRITE_ORDER.len(), 15);
        let ro: std::collections::BTreeSet<_> = READ_ORDER.iter().copied().collect();
        let wo: std::collections::BTreeSet<_> = WRITE_ORDER.iter().copied().collect();
        assert_eq!(ro, wo);
    }
    #[test]
    fn write_order_parents_before_children() {
        let w = WRITE_ORDER;
        let idx = |n: &str| w.iter().position(|&x| x == n).unwrap();
        assert!(idx("Location") < idx("UserMark"));
        assert!(idx("Location") < idx("Note"));
        assert!(idx("Location") < idx("Bookmark"));
        assert!(idx("UserMark") < idx("BlockRange"));
        assert!(idx("Tag") < idx("TagMap"));
        assert!(idx("Note") < idx("TagMap"));
    }
}
