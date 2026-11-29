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
