use crate::model::*;
use std::collections::BTreeMap;

pub struct Database {
    pub locations: Vec<Location>,
    pub notes: Vec<Note>,
    pub tags: Vec<Tag>,
    pub user_marks: Vec<UserMark>,
    pub block_ranges: Vec<BlockRange>,
    pub bookmarks: Vec<Bookmark>,
    pub independent_media: Vec<IndependentMedia>,
    pub input_fields: Vec<InputField>,
    pub playlist_items: Vec<PlaylistItem>,
    pub playlist_item_independent_media_maps: Vec<PlaylistItemIndependentMediaMap>,
    pub playlist_item_location_maps: Vec<PlaylistItemLocationMap>,
    pub playlist_item_markers: Vec<PlaylistItemMarker>,
    pub playlist_item_marker_bible_verse_maps: Vec<PlaylistItemMarkerBibleVerseMap>,
    pub playlist_item_marker_paragraph_maps: Vec<PlaylistItemMarkerParagraphMap>,
    pub tag_maps: Vec<TagMap>,
    pub last_modified: Option<LastModified>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            locations: Vec::new(),
            notes: Vec::new(),
            tags: Vec::new(),
            user_marks: Vec::new(),
            block_ranges: Vec::new(),
            bookmarks: Vec::new(),
            independent_media: Vec::new(),
            input_fields: Vec::new(),
            playlist_items: Vec::new(),
            playlist_item_independent_media_maps: Vec::new(),
            playlist_item_location_maps: Vec::new(),
            playlist_item_markers: Vec::new(),
            playlist_item_marker_bible_verse_maps: Vec::new(),
            playlist_item_marker_paragraph_maps: Vec::new(),
            tag_maps: Vec::new(),
            last_modified: None,
        }
    }
    pub fn counts(&self) -> BTreeMap<String, u64> {
        let mut m = BTreeMap::new();
        m.insert("BlockRange".into(), self.block_ranges.len() as u64);
        m.insert("Bookmark".into(), self.bookmarks.len() as u64);
        m.insert(
            "IndependentMedia".into(),
            self.independent_media.len() as u64,
        );
        m.insert("InputField".into(), self.input_fields.len() as u64);
        m.insert("Location".into(), self.locations.len() as u64);
        m.insert("Note".into(), self.notes.len() as u64);
        m.insert("PlaylistItem".into(), self.playlist_items.len() as u64);
        m.insert(
            "PlaylistItemIndependentMediaMap".into(),
            self.playlist_item_independent_media_maps.len() as u64,
        );
        m.insert(
            "PlaylistItemLocationMap".into(),
            self.playlist_item_location_maps.len() as u64,
        );
        m.insert(
            "PlaylistItemMarker".into(),
            self.playlist_item_markers.len() as u64,
        );
        m.insert(
            "PlaylistItemMarkerBibleVerseMap".into(),
            self.playlist_item_marker_bible_verse_maps.len() as u64,
        );
        m.insert(
            "PlaylistItemMarkerParagraphMap".into(),
            self.playlist_item_marker_paragraph_maps.len() as u64,
        );
        m.insert("Tag".into(), self.tags.len() as u64);
        m.insert("TagMap".into(), self.tag_maps.len() as u64);
        m.insert("UserMark".into(), self.user_marks.len() as u64);
        m
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod db_tests {
    use super::*;
    #[test]
    fn empty_counts_15_zeros() {
        let db = Database::new();
        let c = db.counts();
        assert_eq!(c.len(), 15);
        for v in c.values() {
            assert_eq!(*v, 0);
        }
    }
    #[test]
    fn counts_with_rows() {
        let mut db = Database::new();
        db.locations.push(Location {
            location_id: 1,
            book_number: Some(1),
            chapter_number: Some(2),
            document_id: None,
            track: None,
            issue_tag_number: 3,
            key_symbol: "X".into(),
            meps_language: None,
            r#type: 0,
            title: None,
            specialty: None,
            edition: None,
        });
        assert_eq!(db.counts().get("Location").copied().unwrap_or(0), 1);
    }
}
