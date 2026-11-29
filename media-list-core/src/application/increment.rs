use crate::application::{commit, find_entry_index, now};
use crate::domain::{Entry, MediaSpecifics, Status};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for the `increment_progress` use case.
pub struct IncrementProgressInput {
    /// Id.
    pub id: Option<u32>,
    /// Amount.
    pub amount: i32,
}

/// Increment progress for a media item by ID.
///
/// # Errors
/// Returns `CoreError::NotFound`, `CoreError::NoEligibleEntries`, `CoreError::NoProgressToIncrement`,
/// or a storage error.
pub fn increment_progress<S: ListStore>(
    store: &S,
    input: &IncrementProgressInput,
) -> Result<(), CoreError> {
    let Some(id) = input.id else {
        return Err(CoreError::NoEligibleEntries);
    };

    let mut list = store.load()?;
    let index = find_entry_index(&list, id).ok_or(CoreError::NotFound { id })?;

    let media_item = match &mut list.entries[index] {
        Entry::MediaItem(item) => item,
        Entry::Group(_) => return Err(CoreError::NotAMediaItem { id }),
    };

    match &mut media_item.specifics {
        MediaSpecifics::Series { watched, total, .. } => {
            let new_val = if input.amount >= 0 {
                watched.saturating_add(input.amount as u32)
            } else {
                watched.saturating_sub(input.amount.unsigned_abs())
            };
            *watched = match total {
                Some(total_value) => new_val.min(*total_value),
                None => new_val,
            };
            if *watched == total.unwrap_or(u32::MAX)
                && total.is_some()
                && media_item.status != Status::Completed
            {
                media_item.status = Status::Completed;
                media_item.completed_date = Some(now().date());
            }
            if total.is_some_and(|total_value| *watched < total_value)
                && media_item.status == Status::Completed
            {
                media_item.status = Status::Started;
                media_item.completed_date = None;
            }
        }
        MediaSpecifics::Book { read, total } | MediaSpecifics::Comic { read, total } => {
            let new_val = if input.amount >= 0 {
                read.saturating_add(input.amount as u32)
            } else {
                read.saturating_sub(input.amount.unsigned_abs())
            };
            *read = match total {
                Some(total_value) => new_val.min(*total_value),
                None => new_val,
            };
            if *read == total.unwrap_or(u32::MAX)
                && total.is_some()
                && media_item.status != Status::Completed
            {
                media_item.status = Status::Completed;
                media_item.completed_date = Some(now().date());
            }
            if total.is_some_and(|total_value| *read < total_value)
                && media_item.status == Status::Completed
            {
                media_item.status = Status::Started;
                media_item.completed_date = None;
            }
        }
        MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
            let new_val = *hours + input.amount as f32;
            *hours = new_val.max(0.0);
        }
        MediaSpecifics::Film { .. } => {
            if input.amount > 0 && media_item.status != Status::Completed {
                media_item.status = Status::Completed;
                media_item.completed_date = Some(now().date());
            } else if input.amount < 0 && media_item.status == Status::Completed {
                media_item.status = Status::Planned;
                media_item.completed_date = None;
            }
        }
    }

    media_item.last_modified = now();

    commit(store, &list)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::{
        Entry, MediaItem, MediaList, MediaSpecifics, MediaType, SCHEMA_VERSION, Scores, Status,
    };
    use crate::storage::JsonFileStore;
    use time::OffsetDateTime;

    fn timestamp() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(0).unwrap()
    }

    fn series_item(id: u32, watched: u32, total: Option<u32>) -> MediaItem {
        MediaItem {
            id,
            title: format!("Series {id}"),
            media_type: MediaType::Series,
            status: Status::Started,
            release_year: None,
            completed_date: None,
            scores: Scores::default(),
            specifics: MediaSpecifics::Series {
                watched,
                total,
                episode_duration_min: Some(45),
            },
            note: None,
            parent_id: None,
            tags: Vec::new(),
            created: timestamp(),
            last_modified: timestamp(),
        }
    }

    fn store_with(item: MediaItem) -> (tempfile::TempDir, JsonFileStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        let list = MediaList {
            schema_version: SCHEMA_VERSION,
            entries: vec![Entry::MediaItem(item)],
            tags: TagRegistry::new(),
        };
        store.save(&list).unwrap();
        (dir, store)
    }

    #[test]
    fn increments_and_marks_completed_at_total() {
        let (_dir, store) = store_with(series_item(1, 3, Some(5)));
        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: 2,
            },
        )
        .unwrap();

        let list = store.load().unwrap();
        let Entry::MediaItem(item) = &list.entries[0] else {
            panic!("expected media item");
        };
        assert_eq!(
            item.specifics,
            MediaSpecifics::Series {
                watched: 5,
                total: Some(5),
                episode_duration_min: Some(45)
            }
        );
        assert_eq!(item.status, Status::Completed);
    }

    #[test]
    fn negative_amount_decreases_progress() {
        let (_dir, store) = store_with(series_item(1, 5, Some(10)));
        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: -2,
            },
        )
        .unwrap();

        let list = store.load().unwrap();
        let Entry::MediaItem(item) = &list.entries[0] else {
            panic!("expected media item");
        };
        assert_eq!(
            item.specifics,
            MediaSpecifics::Series {
                watched: 3,
                total: Some(10),
                episode_duration_min: Some(45)
            }
        );
    }

    #[test]
    fn i32_min_amount_saturates_without_panicking() {
        let (_dir, store) = store_with(series_item(1, 5, None));
        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: i32::MIN,
            },
        )
        .unwrap();

        let list = store.load().unwrap();
        let Entry::MediaItem(item) = &list.entries[0] else {
            panic!("expected media item");
        };
        assert_eq!(
            item.specifics,
            MediaSpecifics::Series {
                watched: 0,
                total: None,
                episode_duration_min: Some(45)
            }
        );
    }

    #[test]
    fn film_increment_marks_completed() {
        let item = MediaItem {
            media_type: MediaType::Film,
            specifics: MediaSpecifics::Film { duration_min: 90 },
            ..series_item(1, 0, None)
        };
        let (_dir, store) = store_with(item);
        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: 1,
            },
        )
        .unwrap();
        let list = store.load().unwrap();
        match &list.entries[0] {
            Entry::MediaItem(item) => {
                assert_eq!(item.status, Status::Completed);
                assert!(item.completed_date.is_some());
            }
            Entry::Group(_) => panic!("expected media item"),
        }
    }

    #[test]
    fn negative_increment_reopens_completed_series() {
        let mut item = series_item(1, 5, Some(5));
        item.status = Status::Completed;
        item.completed_date = Some(now().date());
        let (_dir, store) = store_with(item);

        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: -1,
            },
        )
        .unwrap();

        let list = store.load().unwrap();
        match &list.entries[0] {
            Entry::MediaItem(media_item) => {
                assert_eq!(media_item.status, Status::Started);
                assert_eq!(media_item.completed_date, None);
            }
            Entry::Group(_) => panic!("expected media item"),
        }
    }

    #[test]
    fn negative_film_increment_does_not_complete() {
        let item = MediaItem {
            media_type: MediaType::Film,
            specifics: MediaSpecifics::Film { duration_min: 90 },
            ..series_item(1, 0, None)
        };
        let (_dir, store) = store_with(item);
        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: -1,
            },
        )
        .unwrap();
        let list = store.load().unwrap();
        match &list.entries[0] {
            Entry::MediaItem(item) => assert_eq!(item.status, Status::Started),
            Entry::Group(_) => panic!("expected media item"),
        }
    }

    #[test]
    fn negative_film_increment_reopens_completed_film() {
        let mut item = MediaItem {
            media_type: MediaType::Film,
            specifics: MediaSpecifics::Film { duration_min: 90 },
            ..series_item(1, 0, None)
        };
        item.status = Status::Completed;
        item.completed_date = Some(now().date());
        let (_dir, store) = store_with(item);

        increment_progress(
            &store,
            &IncrementProgressInput {
                id: Some(1),
                amount: -1,
            },
        )
        .unwrap();

        let list = store.load().unwrap();
        match &list.entries[0] {
            Entry::MediaItem(item) => {
                assert_eq!(item.status, Status::Planned);
                assert_eq!(item.completed_date, None);
            }
            Entry::Group(_) => panic!("expected media item"),
        }
    }

    #[test]
    fn missing_id_reports_no_eligible_entries() {
        let (_dir, store) = store_with(series_item(1, 0, None));
        let error = increment_progress(
            &store,
            &IncrementProgressInput {
                id: None,
                amount: 1,
            },
        )
        .unwrap_err();
        assert!(matches!(error, CoreError::NoEligibleEntries));
    }
}
