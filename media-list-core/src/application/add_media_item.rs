use crate::application::{commit, empty_specifics, next_id, now};
use crate::domain::{Entry, MediaItem, MediaSpecifics, MediaType, Scores, Status};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for the `add_media_item` use case.
#[derive(Clone)]
pub struct AddMediaItemInput {
    /// Title.
    pub title: String,
    /// Media type.
    pub media_type: MediaType,
    /// Status.
    pub status: Status,
    /// Release year.
    pub release_year: Option<u16>,
    /// Note.
    pub note: Option<String>,
    /// Tags.
    pub tags: Vec<String>,
    /// Parent id.
    pub parent_id: Option<u32>,
    /// Episode runtime in minutes (series only).
    pub episode_runtime: Option<u32>,
    /// Film runtime in minutes (film only).
    pub runtime: Option<u32>,
    /// Play time in hours (video/board games only).
    pub playtime: Option<f32>,
    /// Total episode or chapter count (series/book/comic only).
    pub total: Option<u32>,
    /// Progress value: episodes watched / chapters read (series/book/comic only).
    pub value: Option<u32>,
    /// Full type-specific data, used by JSONL import.
    pub specifics: Option<MediaSpecifics>,
    /// Full ratings, used by JSONL import.
    pub scores: Option<Scores>,
    /// Completed date, used by JSONL import.
    pub completed_date: Option<time::Date>,
}

/// Output from the `add_media_item` use case.
pub struct AddMediaItemOutput {
    /// Id.
    pub id: u32,
    /// Completed date set when the item is completed.
    pub completed_date: Option<time::Date>,
}

/// Add a new media item entry to the list.
///
/// # Errors
/// Returns `CoreError::Validation` if the new item is invalid, or a storage error if saving fails.
pub fn add_media_item<S: ListStore>(
    store: &S,
    input: AddMediaItemInput,
) -> Result<AddMediaItemOutput, CoreError> {
    let mut list = store.load()?;
    let id = next_id(&list)?;

    let completed_date = if input.status == Status::Completed {
        input
            .completed_date
            .or_else(|| Some(time::OffsetDateTime::now_utc().date()))
    } else {
        None
    };

    let mut media_item = MediaItem {
        id,
        title: input.title,
        media_type: input.media_type,
        status: input.status,
        release_year: input.release_year,
        completed_date,
        scores: input.scores.unwrap_or_default(),
        specifics: input
            .specifics
            .unwrap_or_else(|| empty_specifics(input.media_type)),
        note: input.note,
        tags: Vec::new(),
        parent_id: input.parent_id,
        created: now(),
        last_modified: now(),
    };

    crate::application::apply_specific_fields(
        &mut media_item.specifics,
        input.episode_runtime,
        input.runtime,
        input.playtime,
        input.total,
        input.value,
    )?;

    // Validate the media item before adding
    let errors = crate::validation::validate_entry(&Entry::MediaItem(media_item.clone()));
    if !errors.is_empty() {
        return Err(CoreError::Validation(errors));
    }

    media_item.tags = list.tags.resolve_many(&input.tags);
    list.entries.push(Entry::MediaItem(media_item));
    commit(store, &list)?;

    Ok(AddMediaItemOutput { id, completed_date })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MediaList;
    use crate::domain::{Entry, MediaSpecifics, MediaType, Status};
    use crate::error::CoreError;
    use crate::ports::ListStore;
    use std::sync::{Arc, Mutex};

    struct TestStore {
        list: Mutex<MediaList>,
    }

    impl ListStore for TestStore {
        fn load(&self) -> Result<MediaList, crate::storage::StorageError> {
            Ok(self.list.lock().unwrap().clone())
        }

        fn save(&self, list: &MediaList) -> Result<(), crate::storage::StorageError> {
            *self.list.lock().unwrap() = list.clone();
            Ok(())
        }
    }

    fn store_with(list: MediaList) -> Arc<TestStore> {
        Arc::new(TestStore {
            list: Mutex::new(list),
        })
    }

    fn empty_store() -> Arc<TestStore> {
        store_with(MediaList::new())
    }

    fn media_item_input(
        media_type: MediaType,
        total: Option<u32>,
        value: Option<u32>,
    ) -> AddMediaItemInput {
        AddMediaItemInput {
            title: "Test".to_string(),
            media_type,
            status: Status::Planned,
            release_year: None,
            note: None,
            tags: Vec::new(),
            parent_id: None,
            episode_runtime: None,
            runtime: None,
            playtime: None,
            total,
            value,
            specifics: None,
            scores: None,
            completed_date: None,
        }
    }

    #[test]
    fn total_applied_for_series_book_and_comic() {
        for (media_type, specifics_kind) in [
            (
                MediaType::Series,
                MediaSpecifics::Series {
                    watched: 0,
                    total: None,
                    episode_duration_min: None,
                },
            ),
            (
                MediaType::Book,
                MediaSpecifics::Book {
                    read: 0,
                    total: None,
                },
            ),
            (
                MediaType::Comic,
                MediaSpecifics::Comic {
                    read: 0,
                    total: None,
                },
            ),
        ] {
            let store = empty_store();
            let mut input = media_item_input(media_type, Some(10), None);
            input.specifics = Some(specifics_kind);
            let out = add_media_item(store.as_ref(), input).unwrap();
            let list = store.load().unwrap();
            let entry = &list.entries[out.id as usize - 1];
            if let Entry::MediaItem(item) = entry {
                match &item.specifics {
                    MediaSpecifics::Series { total, .. }
                    | MediaSpecifics::Book { total, .. }
                    | MediaSpecifics::Comic { total, .. } => {
                        assert_eq!(*total, Some(10));
                    }
                    _ => panic!("unexpected specifics variant"),
                }
            } else {
                panic!("expected media item");
            }
        }
    }

    #[test]
    fn value_applied_for_series_book_and_comic() {
        for (media_type, specifics_kind) in [
            (
                MediaType::Series,
                MediaSpecifics::Series {
                    watched: 0,
                    total: None,
                    episode_duration_min: None,
                },
            ),
            (
                MediaType::Book,
                MediaSpecifics::Book {
                    read: 0,
                    total: None,
                },
            ),
            (
                MediaType::Comic,
                MediaSpecifics::Comic {
                    read: 0,
                    total: None,
                },
            ),
        ] {
            let store = empty_store();
            let mut input = media_item_input(media_type, None, Some(5));
            input.specifics = Some(specifics_kind);
            let out = add_media_item(store.as_ref(), input).unwrap();
            let list = store.load().unwrap();
            let entry = &list.entries[out.id as usize - 1];
            if let Entry::MediaItem(item) = entry {
                match &item.specifics {
                    MediaSpecifics::Series { watched, .. } => assert_eq!(*watched, 5),
                    MediaSpecifics::Book { read, .. } | MediaSpecifics::Comic { read, .. } => {
                        assert_eq!(*read, 5);
                    }
                    _ => panic!("unexpected specifics variant"),
                }
            } else {
                panic!("expected media item");
            }
        }
    }

    #[test]
    fn value_rejected_for_film_and_game() {
        for media_type in [MediaType::Film, MediaType::VideoGame, MediaType::BoardGame] {
            let store = empty_store();
            let mut input = media_item_input(media_type, None, Some(5));
            input.specifics = Some(match media_type {
                MediaType::Film => MediaSpecifics::Film { duration_min: 90 },
                MediaType::VideoGame => MediaSpecifics::VideoGame { hours: 0.0 },
                MediaType::BoardGame => MediaSpecifics::BoardGame { hours: 0.0 },
                _ => unreachable!(),
            });
            let result = add_media_item(store.as_ref(), input);
            assert!(
                matches!(result, Err(CoreError::SpecificFieldMismatch { field, .. }) if field == crate::error::SpecificField::Value),
                "expected SpecificFieldMismatch for Value on {media_type:?}"
            );
        }
    }

    #[test]
    fn value_none_does_not_change_default_progress() {
        let store = empty_store();
        let input = media_item_input(MediaType::Series, None, None);
        let out = add_media_item(store.as_ref(), input).unwrap();
        let list = store.load().unwrap();
        if let Entry::MediaItem(item) = &list.entries[out.id as usize - 1] {
            if let MediaSpecifics::Series { watched, .. } = &item.specifics {
                assert_eq!(*watched, 0);
            } else {
                panic!("unexpected specifics variant");
            }
        } else {
            panic!("expected media item");
        }
    }

    #[test]
    fn total_rejected_for_film_and_game() {
        for media_type in [MediaType::Film, MediaType::VideoGame, MediaType::BoardGame] {
            let store = empty_store();
            let mut input = media_item_input(media_type, Some(10), None);
            input.specifics = Some(match media_type {
                MediaType::Film => MediaSpecifics::Film { duration_min: 90 },
                MediaType::VideoGame => MediaSpecifics::VideoGame { hours: 0.0 },
                MediaType::BoardGame => MediaSpecifics::BoardGame { hours: 0.0 },
                _ => unreachable!(),
            });
            let result = add_media_item(store.as_ref(), input);
            assert!(
                matches!(result, Err(CoreError::SpecificFieldMismatch { field, .. }) if field == crate::error::SpecificField::Total),
                "expected SpecificFieldMismatch for Total on {media_type:?}"
            );
        }
    }

    #[test]
    fn total_none_does_not_change_default_total() {
        let store = empty_store();
        let input = media_item_input(MediaType::Series, None, None);
        let out = add_media_item(store.as_ref(), input).unwrap();
        let list = store.load().unwrap();
        if let Entry::MediaItem(item) = &list.entries[out.id as usize - 1] {
            if let MediaSpecifics::Series { total, .. } = &item.specifics {
                assert_eq!(*total, None);
            } else {
                panic!("unexpected specifics variant");
            }
        } else {
            panic!("expected media item");
        }
    }
}
