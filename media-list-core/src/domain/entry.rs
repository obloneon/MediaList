use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

use super::tags::TagRegistry;
use super::types::{MediaSpecifics, MediaType, Scores, Status};

/// Current version of the JSON schema.
pub const SCHEMA_VERSION: u32 = 1;

/// A media entry with status, rating, and progress.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MediaItem {
    /// Id.
    pub id: u32,
    /// Title.
    pub title: String,
    /// Media type.
    pub media_type: MediaType,
    /// Status.
    pub status: Status,
    /// Release year.
    pub release_year: Option<u16>,
    /// When the media item's status last transitioned to Completed, if applicable.
    pub completed_date: Option<Date>,
    /// Scores.
    pub scores: Scores,
    /// Specifics.
    pub specifics: MediaSpecifics,
    /// Note.
    pub note: Option<String>,
    /// References the ID of a group, if this entry belongs to one.
    pub parent_id: Option<u32>,
    /// Canonical tag names assigned to this media item.
    #[serde(default)]
    pub tags: Vec<String>,
    /// When this entry was first created.
    pub created: OffsetDateTime,
    /// When this entry was last modified. Stamped automatically on every update.
    pub last_modified: OffsetDateTime,
}

/// A group, such as a season or a film series.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GroupEntry {
    /// Id.
    pub id: u32,
    /// Title.
    pub title: String,
    /// Media type.
    pub media_type: MediaType,
    /// Note.
    pub note: Option<String>,
    /// When this entry was first created.
    pub created: OffsetDateTime,
    /// When this entry was last modified. Stamped automatically on every update.
    pub last_modified: OffsetDateTime,
}

/// A list entry. In JSON, the `type` field represents the variant.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Entry {
    /// Media item.
    MediaItem(MediaItem),
    /// Group of media items.
    Group(GroupEntry),
}

impl Entry {
    /// The ID of this entry, regardless of variant.
    #[must_use]
    pub const fn id(&self) -> u32 {
        match self {
            Self::MediaItem(media_item) => media_item.id,
            Self::Group(group) => group.id,
        }
    }
}

/// The entire list as stored in the JSON file.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct MediaList {
    /// Schema version.
    pub schema_version: u32,
    /// Entries.
    pub entries: Vec<Entry>,
    /// Tag registry.
    #[serde(default)]
    pub tags: TagRegistry,
}

impl MediaList {
    /// Empty list.
    #[must_use]
    pub fn new() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            entries: Vec::new(),
            tags: TagRegistry::new(),
        }
    }
}

impl Default for MediaList {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::types::Rating;

    fn test_timestamp() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap()
    }

    fn sample_scores() -> Scores {
        Scores {
            concept: Some(Rating::new(80)),
            composition: Some(Rating::new(60)),
            presentation: None,
            polish: Some(Rating::new(100)),
            personal: Some(Rating::new(80)),
        }
    }

    #[test]
    fn roundtrip_with_group_child_and_single_entry() {
        let group = Entry::Group(GroupEntry {
            id: 1,
            title: "Breaking Bad".to_string(),
            media_type: MediaType::Series,
            note: Some("Staffeln 1 bis 5".to_string()),
            created: test_timestamp(),
            last_modified: test_timestamp(),
        });

        let child = Entry::MediaItem(MediaItem {
            id: 2,
            title: "Breaking Bad, Staffel 1".to_string(),
            media_type: MediaType::Series,
            status: Status::Completed,
            release_year: Some(2008),
            completed_date: Some(Date::from_calendar_date(2024, time::Month::May, 1).unwrap()),
            scores: sample_scores(),
            specifics: MediaSpecifics::Series {
                watched: 7,
                total: Some(7),
                episode_duration_min: Some(47),
            },
            note: None,
            parent_id: Some(1),
            tags: Vec::new(),
            created: test_timestamp(),
            last_modified: test_timestamp(),
        });

        let single = Entry::MediaItem(MediaItem {
            id: 3,
            title: "Dune".to_string(),
            media_type: MediaType::Book,
            status: Status::Planned,
            release_year: Some(1965),
            completed_date: None,
            scores: Scores::default(),
            specifics: MediaSpecifics::Book {
                read: 0,
                total: Some(612),
            },
            note: None,
            parent_id: None,
            tags: Vec::new(),
            created: test_timestamp(),
            last_modified: test_timestamp(),
        });

        let list = MediaList {
            schema_version: SCHEMA_VERSION,
            entries: vec![group, child, single],
            tags: TagRegistry::new(),
        };

        let json = serde_json::to_string_pretty(&list).unwrap();
        let restored: MediaList = serde_json::from_str(&json).unwrap();

        assert_eq!(list, restored);
    }

    #[test]
    fn invalid_rating_is_rejected_on_deserialize() {
        let json = r#"{"concept": 150}"#;
        let result: Result<Scores, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }
}
