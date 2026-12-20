//! Application services for loading, mutating, importing, and querying lists.

/// Adding new media items.
pub mod add_media_item;
/// Reading and writing configuration.
pub mod config;
/// Deleting media items.
pub mod delete_media_item;
/// Importing entries from structured text.
pub mod import_media_items;
/// Incrementing progress.
pub mod increment;
/// Setting ratings.
pub mod rate;
/// Rebuilding an entry with a different media type.
pub mod rebuild_entry;
/// Searching entries.
pub mod search;
/// Managing tags.
pub mod tags;
/// Updating media items.
pub mod update_media_item;

pub use tags::resolve_tag;

use crate::domain::{Entry, GroupEntry, MediaItem, MediaList, MediaSpecifics, MediaType};
use crate::error::CoreError;
use crate::ports::ListStore;
use crate::validation::validate_list;
use time::OffsetDateTime;

/// Helper to find an entry by ID in a `MediaList`.
#[must_use]
pub fn find_entry(list: &MediaList, id: u32) -> Option<&Entry> {
    list.entries.iter().find(|entry| entry_id(entry) == id)
}

/// Helper to find the index of an entry by ID.
#[must_use]
pub fn find_entry_index(list: &MediaList, id: u32) -> Option<usize> {
    list.entries.iter().position(|entry| entry_id(entry) == id)
}

/// Helper to get the next available ID.
///
/// # Errors
/// Returns `CoreError::IdExhausted` when no unused ID remains.
pub fn next_id(list: &MediaList) -> Result<u32, CoreError> {
    match list.entries.iter().map(entry_id).max() {
        None => Ok(1),
        Some(max_id) => max_id.checked_add(1).ok_or(CoreError::IdExhausted),
    }
}

/// Get the ID from any entry.
#[must_use]
pub const fn entry_id(entry: &Entry) -> u32 {
    entry.id()
}

/// Commit a list after validation.
///
/// # Errors
/// Returns `CoreError::Validation` if the list is invalid, or a storage error if saving fails.
pub fn commit<S: ListStore>(store: &S, list: &MediaList) -> Result<(), CoreError> {
    let errors = validate_list(list);
    if !errors.is_empty() {
        return Err(CoreError::Validation(errors));
    }
    Ok(store.save(list)?)
}

/// Get a media item entry by ID, returning a `CoreError` if not found or not a media item.
///
/// # Errors
/// Returns `CoreError::NotFound` if no entry has the ID, or `CoreError::NotAMediaItem` if it is a group.
pub fn get_media_item(list: &MediaList, id: u32) -> Result<&MediaItem, CoreError> {
    match find_entry(list, id) {
        Some(Entry::MediaItem(item)) => Ok(item),
        Some(Entry::Group(_)) => Err(CoreError::NotAMediaItem { id }),
        None => Err(CoreError::NotFound { id }),
    }
}

/// Get a group entry by ID, returning a `CoreError` if not found or not a group.
///
/// # Errors
/// Returns `CoreError::NotFound` if no entry has the ID, or `CoreError::NotAGroup` if it is a media item.
pub fn get_group(list: &MediaList, id: u32) -> Result<&GroupEntry, CoreError> {
    match find_entry(list, id) {
        Some(Entry::Group(group)) => Ok(group),
        Some(Entry::MediaItem(_)) => Err(CoreError::NotAGroup { id }),
        None => Err(CoreError::NotFound { id }),
    }
}

/// Build empty `MediaSpecifics` for a given media type.
#[must_use]
pub const fn empty_specifics(media_type: MediaType) -> MediaSpecifics {
    match media_type {
        MediaType::Film => MediaSpecifics::Film { duration_min: 0 },
        MediaType::Series => MediaSpecifics::Series {
            watched: 0,
            total: None,
            episode_duration_min: None,
        },
        MediaType::Book => MediaSpecifics::Book {
            read: 0,
            total: None,
        },
        MediaType::Comic => MediaSpecifics::Comic {
            read: 0,
            total: None,
        },
        MediaType::VideoGame => MediaSpecifics::VideoGame { hours: 0.0 },
        MediaType::BoardGame => MediaSpecifics::BoardGame { hours: 0.0 },
    }
}

const fn media_type_for_specifics(specifics: &MediaSpecifics) -> crate::domain::MediaType {
    match specifics {
        MediaSpecifics::Film { .. } => crate::domain::MediaType::Film,
        MediaSpecifics::Series { .. } => crate::domain::MediaType::Series,
        MediaSpecifics::Book { .. } => crate::domain::MediaType::Book,
        MediaSpecifics::Comic { .. } => crate::domain::MediaType::Comic,
        MediaSpecifics::VideoGame { .. } => crate::domain::MediaType::VideoGame,
        MediaSpecifics::BoardGame { .. } => crate::domain::MediaType::BoardGame,
    }
}

/// Apply type-specific fields after validating that they match the media type.
///
/// # Errors
/// Returns `CoreError::SpecificFieldMismatch` when a field is supplied for the wrong media type.
pub(crate) const fn apply_specific_fields(
    specifics: &mut MediaSpecifics,
    episode_runtime: Option<u32>,
    runtime: Option<u32>,
    playtime: Option<f32>,
    total: Option<u32>,
    value: Option<u32>,
) -> Result<(), CoreError> {
    if episode_runtime.is_some() && !matches!(specifics, MediaSpecifics::Series { .. }) {
        return Err(CoreError::SpecificFieldMismatch {
            field: crate::error::SpecificField::EpisodeRuntime,
            media_type: media_type_for_specifics(specifics),
        });
    }
    if runtime.is_some() && !matches!(specifics, MediaSpecifics::Film { .. }) {
        return Err(CoreError::SpecificFieldMismatch {
            field: crate::error::SpecificField::Runtime,
            media_type: media_type_for_specifics(specifics),
        });
    }
    if playtime.is_some()
        && !matches!(
            specifics,
            MediaSpecifics::VideoGame { .. } | MediaSpecifics::BoardGame { .. }
        )
    {
        return Err(CoreError::SpecificFieldMismatch {
            field: crate::error::SpecificField::Playtime,
            media_type: media_type_for_specifics(specifics),
        });
    }
    if total.is_some()
        && !matches!(
            specifics,
            MediaSpecifics::Series { .. }
                | MediaSpecifics::Book { .. }
                | MediaSpecifics::Comic { .. }
        )
    {
        return Err(CoreError::SpecificFieldMismatch {
            field: crate::error::SpecificField::Total,
            media_type: media_type_for_specifics(specifics),
        });
    }
    if value.is_some()
        && !matches!(
            specifics,
            MediaSpecifics::Series { .. }
                | MediaSpecifics::Book { .. }
                | MediaSpecifics::Comic { .. }
        )
    {
        return Err(CoreError::SpecificFieldMismatch {
            field: crate::error::SpecificField::Value,
            media_type: media_type_for_specifics(specifics),
        });
    }

    if let (
        Some(minutes),
        MediaSpecifics::Series {
            episode_duration_min,
            ..
        },
    ) = (episode_runtime, &mut *specifics)
    {
        *episode_duration_min = Some(minutes);
    }

    if let Some(count) = total {
        match &mut *specifics {
            MediaSpecifics::Series { total: t, .. }
            | MediaSpecifics::Book { total: t, .. }
            | MediaSpecifics::Comic { total: t, .. } => *t = Some(count),
            _ => {}
        }
    }

    if let Some(progress) = value {
        match &mut *specifics {
            MediaSpecifics::Series { watched, .. } => *watched = progress,
            MediaSpecifics::Book { read, .. } | MediaSpecifics::Comic { read, .. } => {
                *read = progress;
            }
            _ => {}
        }
    }

    match (specifics, runtime, playtime) {
        (MediaSpecifics::Film { duration_min }, Some(minutes), _) => *duration_min = minutes,
        (
            MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours },
            _,
            Some(playtime),
        ) => *hours = playtime,
        _ => {}
    }

    Ok(())
}

/// Stamp current timestamp.
#[must_use]
pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// Today's date.
#[must_use]
pub fn today() -> time::Date {
    OffsetDateTime::now_utc().date()
}
