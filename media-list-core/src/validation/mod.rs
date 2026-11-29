//! Structural and value validation for media lists.

use std::collections::HashMap;

use crate::domain::{Entry, MediaItem, MediaList, MediaSpecifics, MediaType, Status};

/// Validation failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// Title is empty.
    EmptyTitle {
        /// Entry ID.
        id: u32,
    },
    /// Duplicate entry ID.
    DuplicateId {
        /// Duplicate ID.
        id: u32,
    },
    /// Parent entry does not exist.
    ParentNotFound {
        /// Child ID.
        id: u32,
        /// Missing parent ID.
        parent_id: u32,
    },
    /// Parent is a media item, not a group.
    ParentIsMediaItem {
        /// Child ID.
        id: u32,
        /// Parent ID.
        parent_id: u32,
    },
    /// Child and parent media types differ.
    MediaTypeMismatch {
        /// Child ID.
        id: u32,
        /// Parent ID.
        parent_id: u32,
        /// Child media type.
        child_type: MediaType,
        /// Parent media type.
        parent_type: MediaType,
    },
    /// Progress exceeds total.
    ProgressExceedsTotal {
        /// Entry ID.
        id: u32,
        /// Current progress.
        progress: u32,
        /// Total.
        total: u32,
    },
    /// Completed progress does not match total.
    CompletedProgressMismatch {
        /// Entry ID.
        id: u32,
        /// Current progress.
        progress: u32,
        /// Total.
        total: u32,
    },
    /// Media specifics do not match the media type.
    MediaSpecificsMismatch {
        /// Entry ID.
        id: u32,
        /// Media type.
        media_type: MediaType,
    },
    /// Polish rating is not supported for this media type.
    UnsupportedPolishRating {
        /// Entry ID.
        id: u32,
    },
    /// Duration is invalid.
    InvalidDuration {
        /// Entry ID.
        id: u32,
    },
    /// Hours value is invalid.
    InvalidHours {
        /// Entry ID.
        id: u32,
    },
    /// Total is invalid.
    InvalidTotal {
        /// Entry ID.
        id: u32,
    },
    /// Rating is outside the allowed range.
    InvalidRating {
        /// Entry ID.
        id: u32,
        /// Criterion.
        criterion: crate::media_config::Criterion,
        /// Invalid value.
        value: u8,
    },
    /// Tag is empty.
    EmptyTag {
        /// Entry ID.
        id: u32,
    },
    /// Completed date is inconsistent.
    CompletedDateMismatch {
        /// Entry ID.
        id: u32,
    },
    /// Schema version is unsupported.
    UnsupportedSchemaVersion {
        /// Found version.
        found: u32,
        /// Expected version.
        expected: u32,
    },
}

/// Validate one entry.
#[must_use]
pub fn validate_entry(entry: &Entry) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    match entry {
        Entry::Group(group) => {
            if group.title.trim().is_empty() {
                errors.push(ValidationError::EmptyTitle { id: group.id });
            }
        }
        Entry::MediaItem(media_item) => {
            validate_media_item(media_item, &mut errors);
        }
    }

    errors
}

/// Validate a full list.
#[must_use]
pub fn validate_list(list: &MediaList) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if list.schema_version != crate::domain::SCHEMA_VERSION {
        errors.push(ValidationError::UnsupportedSchemaVersion {
            found: list.schema_version,
            expected: crate::domain::SCHEMA_VERSION,
        });
    }

    let mut id_counts: HashMap<u32, usize> = HashMap::new();

    for entry in &list.entries {
        let id = entry_id(entry);
        let count = id_counts.entry(id).or_insert(0);
        *count += 1;

        // Report each duplicated ID only once, when its second occurrence is found.
        if *count == 2 {
            errors.push(ValidationError::DuplicateId { id });
        }

        errors.extend(validate_entry(entry));
    }

    // Keep only unique IDs so duplicate entries cannot overwrite one another.
    let entries_by_id: HashMap<u32, &Entry> = list
        .entries
        .iter()
        .filter(|entry| id_counts.get(&entry_id(entry)) == Some(&1))
        .map(|entry| (entry_id(entry), entry))
        .collect();

    for entry in &list.entries {
        let Entry::MediaItem(media_item) = entry else {
            continue;
        };

        let Some(parent_id) = media_item.parent_id else {
            continue;
        };

        match entries_by_id.get(&parent_id) {
            // The ID exists more than once, so its parent type cannot be determined.
            // DuplicateId has already been reported.
            None if id_counts.get(&parent_id).copied().unwrap_or(0) > 1 => {}
            None => errors.push(ValidationError::ParentNotFound {
                id: media_item.id,
                parent_id,
            }),
            Some(Entry::MediaItem(_)) => errors.push(ValidationError::ParentIsMediaItem {
                id: media_item.id,
                parent_id,
            }),
            Some(Entry::Group(group)) if group.media_type != media_item.media_type => {
                errors.push(ValidationError::MediaTypeMismatch {
                    id: media_item.id,
                    parent_id,
                    child_type: media_item.media_type,
                    parent_type: group.media_type,
                });
            }
            Some(Entry::Group(_)) => {}
        }
    }

    errors
}

fn validate_media_item(media_item: &MediaItem, errors: &mut Vec<ValidationError>) {
    if media_item.title.trim().is_empty() {
        errors.push(ValidationError::EmptyTitle { id: media_item.id });
    }

    if media_item.media_type != MediaType::VideoGame && media_item.scores.polish.is_some() {
        errors.push(ValidationError::UnsupportedPolishRating { id: media_item.id });
    }

    // Validate rating values are 0-100
    for (criterion, rating) in [
        (
            crate::media_config::Criterion::Concept,
            media_item.scores.concept,
        ),
        (
            crate::media_config::Criterion::Composition,
            media_item.scores.composition,
        ),
        (
            crate::media_config::Criterion::Presentation,
            media_item.scores.presentation,
        ),
        (
            crate::media_config::Criterion::Polish,
            media_item.scores.polish,
        ),
        (
            crate::media_config::Criterion::Personal,
            media_item.scores.personal,
        ),
    ] {
        if let Some(rating_value) = rating
            && rating_value.value() > 100
        {
            errors.push(ValidationError::InvalidRating {
                id: media_item.id,
                criterion,
                value: rating_value.value(),
            });
        }
    }

    if media_item.tags.iter().any(|tag| tag.trim().is_empty()) {
        errors.push(ValidationError::EmptyTag { id: media_item.id });
    }

    if (media_item.status == Status::Completed) != media_item.completed_date.is_some() {
        errors.push(ValidationError::CompletedDateMismatch { id: media_item.id });
    }

    match (&media_item.media_type, &media_item.specifics) {
        (MediaType::Film, MediaSpecifics::Film { .. }) => {
            // A duration of 0 means "unset"; it is filled in later.
        }
        (
            MediaType::Series,
            MediaSpecifics::Series {
                watched,
                total,
                episode_duration_min,
            },
        ) => {
            validate_progress(media_item, *watched, *total, errors);

            if matches!(episode_duration_min, Some(0)) {
                errors.push(ValidationError::InvalidDuration { id: media_item.id });
            }
        }
        (MediaType::Book, MediaSpecifics::Book { read, total })
        | (MediaType::Comic, MediaSpecifics::Comic { read, total }) => {
            validate_progress(media_item, *read, *total, errors);
        }
        (MediaType::VideoGame, MediaSpecifics::VideoGame { hours })
        | (MediaType::BoardGame, MediaSpecifics::BoardGame { hours }) => {
            if !hours.is_finite() || *hours < 0.0 {
                errors.push(ValidationError::InvalidHours { id: media_item.id });
            }
        }
        _ => errors.push(ValidationError::MediaSpecificsMismatch {
            id: media_item.id,
            media_type: media_item.media_type,
        }),
    }
}

fn validate_progress(
    media_item: &MediaItem,
    progress: u32,
    total: Option<u32>,
    errors: &mut Vec<ValidationError>,
) {
    let Some(total) = total else {
        return;
    };

    if total == 0 {
        errors.push(ValidationError::InvalidTotal { id: media_item.id });
        return;
    }

    if progress > total {
        errors.push(ValidationError::ProgressExceedsTotal {
            id: media_item.id,
            progress,
            total,
        });
    }

    if media_item.status == crate::domain::Status::Completed && progress != total {
        errors.push(ValidationError::CompletedProgressMismatch {
            id: media_item.id,
            progress,
            total,
        });
    }
}

const fn entry_id(entry: &Entry) -> u32 {
    entry.id()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::{GroupEntry, Rating, Scores, Status};

    fn timestamp() -> time::OffsetDateTime {
        time::OffsetDateTime::from_unix_timestamp(0).unwrap()
    }

    fn media_item(
        id: u32,
        media_type: MediaType,
        status: Status,
        specifics: MediaSpecifics,
    ) -> Entry {
        Entry::MediaItem(MediaItem {
            id,
            title: format!("MediaItem {id}"),
            media_type,
            status,
            release_year: None,
            completed_date: (status == Status::Completed).then(|| timestamp().date()),
            scores: Scores::default(),
            specifics,
            note: None,
            parent_id: None,
            tags: Vec::new(),
            created: timestamp(),
            last_modified: timestamp(),
        })
    }

    fn group(id: u32, media_type: MediaType) -> Entry {
        Entry::Group(GroupEntry {
            id,
            title: format!("Group {id}"),
            media_type,
            note: None,
            created: timestamp(),
            last_modified: timestamp(),
        })
    }

    fn list(entries: Vec<Entry>) -> MediaList {
        MediaList {
            schema_version: crate::domain::SCHEMA_VERSION,
            entries,
            tags: TagRegistry::new(),
        }
    }

    #[test]
    fn accepts_valid_media_item_and_group() {
        let entries = vec![
            group(1, MediaType::Series),
            Entry::MediaItem(MediaItem {
                id: 2,
                title: "Season 1".to_string(),
                media_type: MediaType::Series,
                status: Status::Completed,
                release_year: None,
                completed_date: Some(timestamp().date()),
                scores: Scores::default(),
                specifics: MediaSpecifics::Series {
                    watched: 8,
                    total: Some(8),
                    episode_duration_min: Some(45),
                },
                note: None,
                parent_id: Some(1),
                tags: Vec::new(),
                created: timestamp(),
                last_modified: timestamp(),
            }),
            media_item(
                3,
                MediaType::Book,
                Status::Started,
                MediaSpecifics::Book {
                    read: 4,
                    total: Some(10),
                },
            ),
        ];

        assert!(validate_list(&list(entries)).is_empty());
    }

    #[test]
    fn rejects_empty_media_item_title() {
        let mut entry = media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 100 },
        );

        if let Entry::MediaItem(media_item) = &mut entry {
            media_item.title = "   ".to_string();
        }

        assert_eq!(
            validate_entry(&entry),
            vec![ValidationError::EmptyTitle { id: 1 }]
        );
    }

    #[test]
    fn rejects_empty_group_title() {
        let mut entry = group(1, MediaType::Film);

        if let Entry::Group(group) = &mut entry {
            group.title.clear();
        }

        assert_eq!(
            validate_entry(&entry),
            vec![ValidationError::EmptyTitle { id: 1 }]
        );
    }

    #[test]
    fn rejects_duplicate_ids() {
        let errors = validate_list(&list(vec![
            group(1, MediaType::Film),
            media_item(
                1,
                MediaType::Film,
                Status::Planned,
                MediaSpecifics::Film { duration_min: 90 },
            ),
        ]));

        assert!(errors.contains(&ValidationError::DuplicateId { id: 1 }));
    }

    #[test]
    fn does_not_check_parent_type_when_parent_id_is_duplicated() {
        let child = Entry::MediaItem(MediaItem {
            id: 2,
            title: "Child".to_string(),
            media_type: MediaType::Series,
            status: Status::Started,
            release_year: None,
            completed_date: None,
            scores: Scores::default(),
            specifics: MediaSpecifics::Series {
                watched: 0,
                total: None,
                episode_duration_min: None,
            },
            note: None,
            parent_id: Some(1),
            tags: Vec::new(),
            created: timestamp(),
            last_modified: timestamp(),
        });

        let errors = validate_list(&list(vec![
            group(1, MediaType::Film),
            media_item(
                1,
                MediaType::Film,
                Status::Planned,
                MediaSpecifics::Film { duration_min: 90 },
            ),
            child,
        ]));

        assert!(errors.contains(&ValidationError::DuplicateId { id: 1 }));
        assert!(!errors.contains(&ValidationError::ParentNotFound {
            id: 2,
            parent_id: 1,
        }));
        assert!(!errors.contains(&ValidationError::ParentIsMediaItem {
            id: 2,
            parent_id: 1,
        }));
        assert!(
            !errors
                .iter()
                .any(|error| matches!(error, ValidationError::MediaTypeMismatch { id: 2, .. }))
        );
    }

    #[test]
    fn rejects_empty_tags() {
        let mut entry = media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 90 },
        );
        if let Entry::MediaItem(media_item) = &mut entry {
            media_item.tags.push(String::new());
        }
        let errors = validate_entry(&entry);
        assert!(
            errors
                .iter()
                .any(|error| matches!(error, ValidationError::EmptyTag { id: 1 }))
        );
    }

    #[test]
    fn rejects_completed_date_mismatch() {
        let mut entry = media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 90 },
        );
        if let Entry::MediaItem(media_item) = &mut entry {
            media_item.status = Status::Completed;
            media_item.completed_date = None;
        }
        let errors = validate_entry(&entry);
        assert!(
            errors
                .iter()
                .any(|error| { matches!(error, ValidationError::CompletedDateMismatch { id: 1 }) })
        );
    }

    #[test]
    fn rejects_non_finite_hours() {
        let entry = media_item(
            1,
            MediaType::VideoGame,
            Status::Started,
            MediaSpecifics::VideoGame { hours: f32::NAN },
        );
        let errors = validate_entry(&entry);
        assert!(
            errors
                .iter()
                .any(|error| matches!(error, ValidationError::InvalidHours { id: 1 }))
        );
    }

    #[test]
    fn rejects_missing_parent() {
        let mut child = media_item(
            2,
            MediaType::Series,
            Status::Started,
            MediaSpecifics::Series {
                watched: 1,
                total: Some(10),
                episode_duration_min: Some(45),
            },
        );

        if let Entry::MediaItem(media_item) = &mut child {
            media_item.parent_id = Some(99);
        }

        let errors = validate_list(&list(vec![child]));

        assert!(errors.contains(&ValidationError::ParentNotFound {
            id: 2,
            parent_id: 99,
        }));
    }

    #[test]
    fn rejects_media_item_as_parent() {
        let mut child = media_item(
            2,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 90 },
        );

        if let Entry::MediaItem(media_item) = &mut child {
            media_item.parent_id = Some(1);
        }

        let errors = validate_list(&list(vec![
            media_item(
                1,
                MediaType::Film,
                Status::Planned,
                MediaSpecifics::Film { duration_min: 90 },
            ),
            child,
        ]));

        assert!(errors.contains(&ValidationError::ParentIsMediaItem {
            id: 2,
            parent_id: 1,
        }));
    }

    #[test]
    fn rejects_child_with_different_media_type_than_group() {
        let mut child = media_item(
            2,
            MediaType::Book,
            Status::Started,
            MediaSpecifics::Book {
                read: 0,
                total: Some(10),
            },
        );

        if let Entry::MediaItem(media_item) = &mut child {
            media_item.parent_id = Some(1);
        }

        let errors = validate_list(&list(vec![group(1, MediaType::Series), child]));

        assert!(errors.contains(&ValidationError::MediaTypeMismatch {
            id: 2,
            parent_id: 1,
            child_type: MediaType::Book,
            parent_type: MediaType::Series,
        }));
    }

    #[test]
    fn rejects_zero_known_totals_for_series_books_and_comics() {
        let cases = [
            (
                MediaType::Series,
                MediaSpecifics::Series {
                    watched: 0,
                    total: Some(0),
                    episode_duration_min: None,
                },
            ),
            (
                MediaType::Book,
                MediaSpecifics::Book {
                    read: 0,
                    total: Some(0),
                },
            ),
            (
                MediaType::Comic,
                MediaSpecifics::Comic {
                    read: 0,
                    total: Some(0),
                },
            ),
        ];

        for (media_type, specifics) in cases {
            let errors = validate_entry(&media_item(1, media_type, Status::Planned, specifics));

            assert!(
                errors.contains(&ValidationError::InvalidTotal { id: 1 }),
                "expected zero total to be rejected for {media_type:?}"
            );
        }
    }

    #[test]
    fn accepts_zero_progress_with_positive_total() {
        let entry = media_item(
            1,
            MediaType::Book,
            Status::Planned,
            MediaSpecifics::Book {
                read: 0,
                total: Some(10),
            },
        );

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn rejects_progress_exceeding_known_total() {
        let errors = validate_entry(&media_item(
            1,
            MediaType::Book,
            Status::Started,
            MediaSpecifics::Book {
                read: 11,
                total: Some(10),
            },
        ));

        assert!(errors.contains(&ValidationError::ProgressExceedsTotal {
            id: 1,
            progress: 11,
            total: 10,
        }));
    }

    #[test]
    fn accepts_completed_media_item_when_progress_matches_total() {
        let entry = media_item(
            1,
            MediaType::Comic,
            Status::Completed,
            MediaSpecifics::Comic {
                read: 12,
                total: Some(12),
            },
        );

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn rejects_completed_media_item_when_progress_does_not_match_total() {
        let errors = validate_entry(&media_item(
            1,
            MediaType::Series,
            Status::Completed,
            MediaSpecifics::Series {
                watched: 8,
                total: Some(10),
                episode_duration_min: Some(45),
            },
        ));

        assert!(
            errors.contains(&ValidationError::CompletedProgressMismatch {
                id: 1,
                progress: 8,
                total: 10,
            })
        );
    }

    #[test]
    fn does_not_require_matching_progress_when_total_is_unknown() {
        let entry = media_item(
            1,
            MediaType::Book,
            Status::Completed,
            MediaSpecifics::Book {
                read: 12,
                total: None,
            },
        );

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn rejects_media_specifics_that_do_not_match_media_type() {
        let errors = validate_entry(&media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Book {
                read: 0,
                total: Some(10),
            },
        ));

        assert!(errors.contains(&ValidationError::MediaSpecificsMismatch {
            id: 1,
            media_type: MediaType::Film,
        }));
    }

    #[test]
    fn rejects_polish_rating_for_non_video_game() {
        let mut entry = media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 90 },
        );

        if let Entry::MediaItem(media_item) = &mut entry {
            media_item.scores.polish = Some(Rating::new(80));
        }

        let errors = validate_entry(&entry);

        assert!(errors.contains(&ValidationError::UnsupportedPolishRating { id: 1 }));
    }

    #[test]
    fn accepts_polish_rating_for_video_game() {
        let mut entry = media_item(
            1,
            MediaType::VideoGame,
            Status::Started,
            MediaSpecifics::VideoGame { hours: 2.5 },
        );

        if let Entry::MediaItem(media_item) = &mut entry {
            media_item.scores.polish = Some(Rating::new(80));
        }

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn accepts_zero_film_duration_as_unset() {
        let entry = media_item(
            1,
            MediaType::Film,
            Status::Planned,
            MediaSpecifics::Film { duration_min: 0 },
        );

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn rejects_zero_episode_duration() {
        let errors = validate_entry(&media_item(
            1,
            MediaType::Series,
            Status::Started,
            MediaSpecifics::Series {
                watched: 0,
                total: None,
                episode_duration_min: Some(0),
            },
        ));

        assert!(errors.contains(&ValidationError::InvalidDuration { id: 1 }));
    }

    #[test]
    fn rejects_negative_or_non_finite_game_hours() {
        for hours in [-1.0, f32::NAN, f32::INFINITY] {
            let errors = validate_entry(&media_item(
                1,
                MediaType::VideoGame,
                Status::Started,
                MediaSpecifics::VideoGame { hours },
            ));

            assert!(
                errors.contains(&ValidationError::InvalidHours { id: 1 }),
                "expected invalid-hours error for {hours:?}"
            );
        }
    }

    #[test]
    fn accepts_zero_game_hours() {
        let entry = media_item(
            1,
            MediaType::BoardGame,
            Status::Planned,
            MediaSpecifics::BoardGame { hours: 0.0 },
        );

        assert!(validate_entry(&entry).is_empty());
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let mut media_list = list(Vec::new());
        media_list.schema_version += 1;

        let errors = validate_list(&media_list);

        assert!(errors.contains(&ValidationError::UnsupportedSchemaVersion {
            found: crate::domain::SCHEMA_VERSION + 1,
            expected: crate::domain::SCHEMA_VERSION,
        }));
    }
}
