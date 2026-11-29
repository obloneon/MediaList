use crate::application::{commit, find_entry_index, next_id, now};
use crate::domain::{Entry, GroupEntry, MediaItem, MediaType, Scores};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for rebuilding an entry with a different media type.
#[derive(Clone, Copy)]
pub struct RebuildEntryInput {
    /// Id.
    pub id: u32,
    /// Media type.
    pub media_type: MediaType,
}

/// Output from rebuilding an entry.
pub struct RebuildEntryOutput {
    /// Id.
    pub id: u32,
}

/// Replace an entry with a copy that has a different media type.
///
/// Type-specific data and ratings are reset because they are not portable
/// across media types. Groups can only be rebuilt while they have no children.
///
/// # Errors
/// Returns `CoreError::NotFound`, `CoreError::SameMediaType`,
/// `CoreError::GroupHasChildren`, `CoreError::Validation`, or a storage error.
pub fn rebuild_entry<S: ListStore>(
    store: &S,
    input: RebuildEntryInput,
) -> Result<RebuildEntryOutput, CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;
    let old = list.entries[index].clone();

    let old_media_type = match &old {
        Entry::MediaItem(media_item) => media_item.media_type,
        Entry::Group(group) => group.media_type,
    };
    if old_media_type == input.media_type {
        return Err(CoreError::SameMediaType { id: input.id });
    }

    if matches!(&old, Entry::Group(_))
        && list.entries.iter().any(|candidate| {
            matches!(
                candidate,
                Entry::MediaItem(media_item) if media_item.parent_id == Some(input.id)
            )
        })
    {
        return Err(CoreError::GroupNotEmpty { id: input.id });
    }

    let id = next_id(&list)?;
    let timestamp = now();
    let rebuilt = match old {
        Entry::MediaItem(media_item) => Entry::MediaItem(MediaItem {
            id,
            title: media_item.title,
            media_type: input.media_type,
            status: media_item.status,
            release_year: media_item.release_year,
            completed_date: (media_item.status == crate::domain::Status::Completed)
                .then_some(media_item.completed_date)
                .flatten(),
            scores: Scores::default(),
            specifics: crate::application::empty_specifics(input.media_type),
            note: media_item.note,
            parent_id: media_item.parent_id,
            tags: media_item.tags,
            created: timestamp,
            last_modified: timestamp,
        }),
        Entry::Group(group) => Entry::Group(GroupEntry {
            id,
            title: group.title,
            media_type: input.media_type,
            note: group.note,
            created: timestamp,
            last_modified: timestamp,
        }),
    };

    list.entries[index] = rebuilt;
    commit(store, &list)?;

    Ok(RebuildEntryOutput { id })
}
