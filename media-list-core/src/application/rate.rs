use crate::application::{commit, find_entry_index, now};
use crate::domain::{Entry, Rating};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for the rate use case.
pub struct RateMediaItemInput {
    /// Id.
    pub id: u32,
    /// Concept.
    pub concept: Option<u8>,
    /// Composition.
    pub composition: Option<u8>,
    /// Presentation.
    pub presentation: Option<u8>,
    /// Polish.
    pub polish: Option<u8>,
    /// Personal.
    pub personal: Option<u8>,
}

/// Set ratings for a media item entry.
///
/// # Errors
/// Returns `CoreError::NotFound` or a storage error.
pub fn rate_media_item<S: ListStore>(
    store: &S,
    input: &RateMediaItemInput,
) -> Result<(), CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;

    let media_item = match &mut list.entries[index] {
        Entry::MediaItem(item) => item,
        Entry::Group(_) => return Err(CoreError::NotAMediaItem { id: input.id }),
    };

    let mut scores = media_item.scores;

    if let Some(value) = input.concept {
        scores.concept = Some(Rating::new(value));
    }
    if let Some(value) = input.composition {
        scores.composition = Some(Rating::new(value));
    }
    if let Some(value) = input.presentation {
        scores.presentation = Some(Rating::new(value));
    }
    if let Some(value) = input.polish {
        scores.polish = Some(Rating::new(value));
    }
    if let Some(value) = input.personal {
        scores.personal = Some(Rating::new(value));
    }

    media_item.scores = scores;
    media_item.last_modified = now();

    commit(store, &list)?;
    Ok(())
}
