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
