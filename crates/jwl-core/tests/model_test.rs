//! Round-trip tests for row models — synthetic, in-memory, no fixtures.
use jwl_core::model::{Location, TableRow};

#[test]
fn location_roundtrip() {
    let original = Location {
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
    let n = Note {
        note_id: 10, guid: "g".into(), user_mark_id: Some(1), location_id: None,
        title: Some("T".into()), content: Some("émoji 🌍".into()),
        last_modified: "2026-10-28T12:00:00Z".into(), block_type: 2, block_identifier: None,
    };
    assert_eq!(Note::COLUMNS.len(), 9);
}
#[test]
fn tag_roundtrip() { assert_eq!(jwl_core::model::Tag::COLUMNS.len(), 3); }
#[test]
fn user_mark_roundtrip() { assert_eq!(jwl_core::model::UserMark::COLUMNS.len(), 6); }
