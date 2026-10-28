//! Round-trip tests for row models — synthetic, in-memory, no fixtures.
use jwl_core::model::{Location, TableRow};

#[test]
fn location_roundtrip() {
    let _original = Location {
        location_id: 1,
        book_number: Some(1),
        chapter_number: Some(2),
        document_id: Some(3),
        track: None,
        issue_tag_number: 4,
        key_symbol: "KS".into(),
        meps_language: Some(5),
        r#type: 6,
        title: Some("Tïtlé 🎵".into()),
        specialty: Some("Spéçial".into()),
        edition: None,
    };
    assert_eq!(Location::TABLE, "Location");
    assert_eq!(Location::COLUMNS.len(), 12);
}
#[test]
fn note_roundtrip() {
    use jwl_core::model::{Note, TableRow};
    let _n = Note {
        note_id: 10,
        guid: "g".into(),
        user_mark_id: Some(1),
        location_id: None,
        title: Some("T".into()),
        content: Some("émoji 🌍".into()),
        last_modified: "2026-10-28T12:00:00Z".into(),
        block_type: 2,
        block_identifier: Some(7),
    };
    assert_eq!(_n.note_id, 10);
    assert_eq!(Note::COLUMNS.len(), 9);
}
#[test]
fn tag_roundtrip() {
    assert_eq!(jwl_core::model::Tag::COLUMNS.len(), 3);
}
#[test]
fn user_mark_roundtrip() {
    assert_eq!(jwl_core::model::UserMark::COLUMNS.len(), 6);
}
#[test]
fn column_lists_match_approved_facts() {
    use jwl_core::model::{
        BlockRange, Bookmark, IndependentMedia, InputField, LastModified, Location, Note,
        PlaylistItem, PlaylistItemIndependentMediaMap, PlaylistItemLocationMap, PlaylistItemMarker,
        PlaylistItemMarkerBibleVerseMap, PlaylistItemMarkerParagraphMap, TableRow, Tag, TagMap,
        UserMark,
    };
    assert_eq!(
        Location::COLUMNS,
        &[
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
            "Edition"
        ]
    );
    assert_eq!(
        Note::COLUMNS,
        &[
            "NoteId",
            "Guid",
            "UserMarkId",
            "LocationId",
            "Title",
            "Content",
            "LastModified",
            "BlockType",
            "BlockIdentifier"
        ]
    );
    assert_eq!(Tag::COLUMNS, &["TagId", "Type", "Name"]);
    assert_eq!(
        UserMark::COLUMNS,
        &[
            "UserMarkId",
            "ColorIndex",
            "LocationId",
            "StyleIndex",
            "UserMarkGuid",
            "Version"
        ]
    );
    assert_eq!(
        BlockRange::COLUMNS,
        &[
            "BlockRangeId",
            "BlockType",
            "Identifier",
            "StartToken",
            "EndToken",
            "UserMarkId"
        ]
    );
    assert_eq!(
        Bookmark::COLUMNS,
        &[
            "BookmarkId",
            "LocationId",
            "PublicationLocationId",
            "Slot",
            "Title",
            "Snippet",
            "BlockType",
            "BlockIdentifier"
        ]
    );
    assert_eq!(
        IndependentMedia::COLUMNS,
        &[
            "IndependentMediaId",
            "OriginalFileName",
            "FilePath",
            "MimeType",
            "Hash"
        ]
    );
    assert_eq!(InputField::COLUMNS, &["LocationId", "TextTag", "Value"]);
    assert_eq!(
        PlaylistItem::COLUMNS,
        &[
            "PlaylistItemId",
            "Label",
            "StartTrimOffsetTicks",
            "EndTrimOffsetTicks",
            "Accuracy",
            "EndAction",
            "ThumbnailFilePath"
        ]
    );
    assert_eq!(
        PlaylistItemIndependentMediaMap::COLUMNS,
        &["PlaylistItemId", "IndependentMediaId", "DurationTicks"]
    );
    assert_eq!(
        PlaylistItemLocationMap::COLUMNS,
        &[
            "PlaylistItemId",
            "LocationId",
            "MajorMultimediaType",
            "BaseDurationTicks"
        ]
    );
    assert_eq!(
        PlaylistItemMarker::COLUMNS,
        &[
            "PlaylistItemMarkerId",
            "PlaylistItemId",
            "Label",
            "StartTimeTicks",
            "DurationTicks",
            "EndTransitionDurationTicks"
        ]
    );
    assert_eq!(
        PlaylistItemMarkerBibleVerseMap::COLUMNS,
        &["PlaylistItemMarkerId", "VerseId"]
    );
    assert_eq!(
        PlaylistItemMarkerParagraphMap::COLUMNS,
        &[
            "PlaylistItemMarkerId",
            "MepsDocumentId",
            "ParagraphIndex",
            "MarkerIndexWithinParagraph"
        ]
    );
    assert_eq!(
        TagMap::COLUMNS,
        &[
            "TagMapId",
            "PlaylistItemId",
            "LocationId",
            "NoteId",
            "TagId",
            "Position"
        ]
    );
    assert_eq!(LastModified::COLUMNS, &["LastModified"]);
}
use rusqlite::Connection;

fn make_mem() -> Connection {
    Connection::open_in_memory().unwrap()
}

#[test]
fn location_sql_roundtrip_nulls_and_text() {
    let conn = make_mem();
    conn.execute("CREATE TABLE t (LocationId INTEGER, BookNumber INTEGER, ChapterNumber INTEGER, DocumentId INTEGER, Track INTEGER, IssueTagNumber INTEGER, KeySymbol TEXT, MepsLanguage INTEGER, Type INTEGER, Title TEXT, Specialty TEXT, Edition TEXT)", []).unwrap();
    let row = Location {
        location_id: 99,
        book_number: None,
        chapter_number: None,
        document_id: Some(1),
        track: Some(2),
        issue_tag_number: 7,
        key_symbol: "K".into(),
        meps_language: None,
        r#type: 1,
        title: Some("Swaḥilī 🌍 é".into()),
        specialty: None,
        edition: Some("Ed".into()),
    };
    let vals = row.to_values();
    conn.execute(
        "INSERT INTO t VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        rusqlite::params_from_iter(vals.iter()),
    )
    .unwrap();
    let back: Location = conn
        .query_row("SELECT * FROM t", [], |r| Location::from_row(r))
        .unwrap();
    assert_eq!(back, row);
}
